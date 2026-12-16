//! Vorschläge aus Modelldatei und Hardware. Sie sperren nie etwas und
//! überschreiben keine Werte, die der User selbst gesetzt hat.

use super::{
    FileInfo, Format, Kind,
    detect::{InputRule, Mode},
    registry::Model,
};
use crate::hardware::Memory;
use serde::Serialize;
use serde_json::{Map, Value, json};

const CONTEXT_STEPS: [u64; 7] = [2048, 4096, 8192, 16384, 32768, 65536, 131072];
/// Reserve für Rechenpuffer und Desktop. Ein Erfahrungswert, kein Messwert.
const RESERVE: u64 = 1 << 30;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    Gpu,
    Mixed,
    Ram,
    TooLarge,
}

#[derive(Debug, Serialize)]
pub struct Estimate {
    pub weights: u64,
    /// `None`, wenn die Datei nicht genug für eine Schätzung verrät.
    pub context: Option<u64>,
    pub fit: Fit,
}

#[derive(Debug, Serialize)]
pub struct Candidate {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct Part {
    pub role: String,
    /// Was an dieser Stelle gebraucht wird. Leer, wenn die Vorlage nichts Genaues sagt.
    pub wants: Vec<String>,
    /// Es geht auch ohne, dann fehlt z. B. der Ton.
    pub optional: bool,
    pub candidates: Vec<Candidate>,
}

/// Eine Art, dem Modell Bilder vorzugeben.
#[derive(Debug, Serialize)]
pub struct Input {
    pub mode: Mode,
    pub max: usize,
    /// Die Seite bietet es an: Das Modell kann es und alles Nötige ist da, oder der User will es so.
    pub enabled: bool,
    /// Ohne Zutun des Users bliebe es aus, auch wenn alles da ist.
    pub manual: bool,
    /// Zusätzliche Dateien dafür.
    pub parts: Vec<Part>,
    #[serde(skip)]
    pub script: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Suggestion {
    pub params: Map<String, Value>,
    pub estimate: Estimate,
    pub parts: Vec<Part>,
    pub inputs: Vec<Input>,
    /// Hinweis-Codes, die die UI übersetzt.
    pub notes: Vec<&'static str>,
}

/// Die Engine hält bei gleitendem Fenster zusätzlich einen Verarbeitungsblock vor.
const WINDOW_EXTRA: u64 = 512;

/// Speicherbedarf des Kontexts (16-Bit-Cache), Schicht für Schicht gerechnet.
/// Sparsame Schichten zählen nur, wenn die Datei sie eindeutig angibt. Sonst ist
/// das Ergebnis eine Obergrenze.
fn context_bytes(info: &FileInfo, context: u64) -> Option<u64> {
    let layers = info.number("block_count").filter(|n| *n <= 10_000)?;
    let heads = info.number("attention.head_count");
    let kv_heads = info.arch_value("attention.head_count_kv");
    let width = |key: &str| {
        info.number(key).or_else(|| {
            info.number("embedding_length")?
                .checked_div(heads.filter(|h| *h > 0)?)
        })
    };
    let key = width("attention.key_length")?;
    let value = width("attention.value_length")?;
    let window = info.number("attention.sliding_window");
    let pattern = info
        .arch_value("attention.sliding_window_pattern")
        .and_then(Value::as_array);
    // Bei Mischbauarten hat nur jede n-te Schicht einen wachsenden Cache.
    let interval = info.number("full_attention_interval").filter(|n| *n > 0);

    let mut total: u64 = 0;
    for layer in 0..layers {
        if interval.is_some_and(|n| (layer + 1) % n != 0) {
            continue;
        }
        let index = layer as usize;
        let heads = match kv_heads {
            Some(Value::Array(per_layer)) => per_layer.get(index)?.as_u64()?,
            Some(v) => v.as_u64()?,
            None => heads?,
        };
        let sliding = pattern.and_then(|p| p.get(index)?.as_bool()) == Some(true);
        let (tokens, width) = match window {
            Some(w) if sliding => (
                context.min(w.saturating_add(WINDOW_EXTRA)),
                info.number("attention.key_length_swa")
                    .unwrap_or(key)
                    .saturating_add(info.number("attention.value_length_swa").unwrap_or(value)),
            ),
            _ => (context, key.saturating_add(value)),
        };
        total = total.saturating_add(
            tokens
                .saturating_mul(heads)
                .saturating_mul(width)
                .saturating_mul(2),
        );
    }
    Some(total)
}

const OPTIONAL_PARTS: &[&str] = &["audio_vae"];
/// Stellen, die ein Modell unbekannter Bauart anbietet, wenn der User die Art selbst wählt.
const ALL_PARTS: &[&str] = &["vae", "llm", "text_encoder", "clip_l", "clip_g"];

fn parts(model: &Model, all: &[Model]) -> Vec<Part> {
    let detection = &model.detection;
    if matches!(model.kind, Kind::Image | Kind::Video) && detection.kind != model.kind {
        // Hier weiß die App nicht, was passt. Also nichts vorschlagen und nichts verlangen.
        return ALL_PARTS
            .iter()
            .map(|role| Part {
                role: role.to_string(),
                wants: vec![],
                optional: true,
                candidates: vec![],
            })
            .collect();
    }
    detection
        .needs
        .iter()
        .map(|role| {
            let wants = detection.wants.get(role).cloned().unwrap_or_default();
            part(role, wants, OPTIONAL_PARTS.contains(&role.as_str()), all)
        })
        .collect()
}

fn part(role: &str, wants: Vec<String>, optional: bool, all: &[Model]) -> Part {
    let fits = |m: &&Model| {
        !m.missing
            && if wants.is_empty() {
                m.detection.role.as_deref() == Some(role)
            } else {
                m.detection
                    .family
                    .as_ref()
                    .is_some_and(|f| wants.contains(f))
            }
    };
    Part {
        candidates: all
            .iter()
            .filter(fits)
            .map(|m| Candidate {
                id: m.id,
                name: m.name.clone(),
            })
            .collect(),
        role: role.to_string(),
        optional,
        wants,
    }
}

/// Eigene Wahl des Users für eine Stelle, sonst das einzige passende Teil. Bei mehreren
/// passenden rät die App nicht.
pub fn chosen(part: &Part, params: &Map<String, Value>) -> Option<i64> {
    params
        .get(&format!("part.{}", part.role))
        .and_then(Value::as_i64)
        .or(match part.candidates.as_slice() {
            [only] => Some(only.id),
            _ => None,
        })
}

/// Was jedes Modell dieser Art können könnte. Nennt die Vorlage es nicht, kann der User es
/// trotzdem einschalten.
fn general(kind: Kind) -> &'static [Mode] {
    match kind {
        Kind::Image => &[Mode::Layout, Mode::Template],
        Kind::Video => &[Mode::Start],
        _ => &[],
    }
}

fn inputs(model: &Model, parts: &[Part], all: &[Model]) -> Vec<Input> {
    let known = (model.detection.kind == model.kind)
        .then(|| model.detection.inputs.clone())
        .flatten();
    let mut rules = known.unwrap_or_else(|| {
        // Kennt die App das Modell nicht genau, bietet sie nur das Übliche an.
        general(model.kind)
            .iter()
            .take(1)
            .map(|mode| InputRule::new(*mode, false))
            .collect()
    });
    for mode in general(model.kind) {
        if !rules.iter().any(|r| r.mode == *mode) {
            rules.push(InputRule::new(*mode, true));
        }
    }
    // Was der Text-Encoder schon enthält, muss nicht als eigene Datei da sein.
    let encoder = parts
        .iter()
        .find(|p| p.role == "llm")
        .and_then(|p| chosen(p, &model.params))
        .and_then(|id| all.iter().find(|m| m.id == id));
    let included = |role: &String| encoder.is_some_and(|m| m.detection.includes.contains(role));

    rules
        .into_iter()
        .map(|rule| {
            let parts: Vec<Part> = rule
                .needs
                .iter()
                .filter(|(role, _)| !included(role))
                .map(|(role, wants)| part(role, wants.clone(), wants.is_empty(), all))
                .collect();
            let complete = parts.iter().all(|p| {
                p.optional || !p.candidates.is_empty() || chosen(p, &model.params).is_some()
            });
            let own = model.params.get(rule.mode.key()).and_then(Value::as_str);
            Input {
                mode: rule.mode,
                max: rule.max,
                enabled: match own {
                    Some("on") => true,
                    Some("off") => false,
                    _ => !rule.manual && complete,
                },
                manual: rule.manual,
                parts,
                script: rule.script,
            }
        })
        .collect()
}

pub fn suggest(model: &Model, all: &[Model], memory: &Memory) -> Suggestion {
    let mut params = Map::new();
    let mut notes = Vec::new();
    let vram = memory.vram_free.unwrap_or(memory.vram_total);
    let both = vram.saturating_add(memory.ram_free);
    let mut context = None;
    params.extend(model.detection.defaults.clone());

    if model.kind == Kind::Text && model.info.format == Format::Gguf {
        let limit = model.info.number("context_length");
        if let Some(limit) = limit.filter(|_| context_bytes(&model.info, 1).is_some()) {
            let cache = |ctx: u64| context_bytes(&model.info, ctx).unwrap_or(u64::MAX);
            let need = |ctx: u64| {
                model
                    .size
                    .saturating_add(cache(ctx))
                    .saturating_add(RESERVE)
            };
            let steps = || CONTEXT_STEPS.iter().copied().filter(|c| *c <= limit);
            let smallest = limit.min(CONTEXT_STEPS[0]);
            // Passt das Modell ganz auf die GPU, den größten Kontext nehmen, der dort
            // noch Platz hat. Sonst einen brauchbaren mittleren Kontext im Gesamtspeicher.
            let ctx = if need(smallest) <= vram {
                steps().filter(|c| need(*c) <= vram).max()
            } else {
                steps().filter(|c| *c <= 8192 && need(*c) <= both).max()
            }
            .unwrap_or(smallest);
            params.insert("context".into(), json!(ctx));
            context = Some(cache(ctx));
        } else {
            notes.push("context_unknown");
        }
        params.insert("gpu_layers".into(), json!("auto"));
    }
    if memory.vram_free.is_none() && memory.vram_total > 0 {
        notes.push("vram_free_unknown");
    }

    let total = model
        .size
        .saturating_add(context.unwrap_or(0))
        .saturating_add(RESERVE);
    let fit = if total <= vram {
        Fit::Gpu
    } else if total <= both && memory.vram_total > 0 {
        Fit::Mixed
    } else if total <= memory.ram_free {
        Fit::Ram
    } else {
        Fit::TooLarge
    };

    let parts = parts(model, all);
    Suggestion {
        params,
        inputs: inputs(model, &parts, all),
        estimate: Estimate {
            weights: model.size,
            context,
            fit,
        },
        parts,
        notes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{detect::Detection, gguf};

    const GB: u64 = 1 << 30;

    fn model(size: u64, numbers: &[(&str, u32)]) -> Model {
        let data = gguf::tests::sample("m", numbers, &["t"]);
        Model {
            id: 1,
            path: String::new(),
            folder_id: None,
            name: "m".into(),
            size,
            info: gguf::parse(&data[..]).unwrap(),
            detection: Detection {
                kind: Kind::Text,
                role: None,
                label: None,
                needs: vec![],
                wants: Default::default(),
                family: None,
                bundled: false,
                target: None,
                fits: vec![],
                includes: vec![],
                inputs: None,
                defaults: Map::new(),
            },
            kind_override: None,
            kind: Kind::Text,
            params: Map::new(),
            missing: false,
        }
    }

    fn memory(vram: u64, ram: u64) -> Memory {
        Memory {
            ram_total: ram,
            ram_free: ram,
            vram_total: vram,
            vram_free: Some(vram),
        }
    }

    // 32 Schichten * 8 KV-Köpfe * (128 + 128) * 2 Byte = 128 KiB pro Token
    const NUMBERS: [(&str, u32); 5] = [
        ("m.block_count", 32),
        ("m.context_length", 131072),
        ("m.embedding_length", 4096),
        ("m.attention.head_count", 32),
        ("m.attention.head_count_kv", 8),
    ];

    #[test]
    fn context_follows_memory() {
        let m = model(5 * GB, &NUMBERS);
        let small = suggest(&m, &[], &memory(12 * GB, 32 * GB));
        assert_eq!(small.params["context"], 32768);
        assert_eq!(small.estimate.context, Some(4 * GB));
        assert_eq!(small.estimate.fit, Fit::Gpu);
        let big = suggest(&m, &[], &memory(96 * GB, 32 * GB));
        assert_eq!(big.params["context"], 131072);
        let split = suggest(&model(20 * GB, &NUMBERS), &[], &memory(12 * GB, 32 * GB));
        assert_eq!(split.params["context"], 8192);
        assert_eq!(split.estimate.fit, Fit::Mixed);
    }

    #[test]
    fn sparse_layers_need_less() {
        // Nur jede vierte von 32 Schichten wächst mit: ein Viertel des vollen Bedarfs.
        let mut hybrid = model(5 * GB, &NUMBERS);
        let full = context_bytes(&hybrid.info, 32768).unwrap();
        hybrid
            .info
            .metadata
            .insert("m.full_attention_interval".into(), json!(4));
        assert_eq!(context_bytes(&hybrid.info, 32768), Some(full / 4));

        // Alle bis auf eine Schicht sehen nur ein Fenster von 1024 Token.
        let mut sliding = model(5 * GB, &NUMBERS);
        let pattern: Vec<bool> = (0..32).map(|i| i != 31).collect();
        let metadata = &mut sliding.info.metadata;
        metadata.insert("m.attention.sliding_window".into(), json!(1024));
        metadata.insert("m.attention.sliding_window_pattern".into(), json!(pattern));
        let per_layer_token = 8 * (128 + 128) * 2;
        assert_eq!(
            context_bytes(&sliding.info, 32768),
            Some(per_layer_token * (32768 + 31 * 1536))
        );
        // Ohne Angabe, welche Schichten es betrifft, bleibt es bei der Obergrenze.
        sliding
            .info
            .metadata
            .remove("m.attention.sliding_window_pattern");
        assert_eq!(context_bytes(&sliding.info, 32768), Some(full));
    }

    #[test]
    fn only_fitting_parts_are_candidates() {
        let mut image = model(GB, &[]);
        image.kind = Kind::Image;
        image.detection.kind = Kind::Image;
        image.detection.needs = vec!["llm".into(), "vae".into()];
        image
            .detection
            .wants
            .insert("llm".into(), vec!["Passend".into()]);
        let with = |id, role: Option<&str>, family: Option<&str>| {
            let mut m = model(GB, &[]);
            m.id = id;
            m.detection.role = role.map(Into::into);
            m.detection.family = family.map(Into::into);
            m
        };
        let all = [
            with(2, None, Some("Passend")), // ein Textmodell, das auch als Encoder dient
            with(3, Some("llm"), Some("Anderes")),
            with(4, Some("vae"), None),
        ];
        let parts = suggest(&image, &all, &memory(12 * GB, 32 * GB)).parts;
        let ids = |i: usize| parts[i].candidates.iter().map(|c| c.id).collect::<Vec<_>>();
        assert_eq!((ids(0), ids(1)), (vec![2], vec![4]));

        // Selbst gewählte Art bei unbekannter Bauart: alles anbieten, nichts verlangen.
        image.detection.kind = Kind::Unknown;
        let parts = suggest(&image, &all, &memory(12 * GB, 32 * GB)).parts;
        assert!(parts.iter().all(|p| p.optional && p.candidates.is_empty()));
        assert!(parts.iter().any(|p| p.role == "vae"));
    }

    #[test]
    fn image_inputs_depend_on_what_is_there() {
        let mut main = model(GB, &[]);
        main.kind = Kind::Image;
        main.detection.kind = Kind::Image;
        main.detection.needs = vec!["llm".into()];
        let needs = [("lora_person", "Person"), ("vision_projector", "Sehen")];
        main.detection.inputs = Some(vec![
            InputRule::new(Mode::Layout, false),
            InputRule {
                needs: needs
                    .iter()
                    .map(|(role, family)| (role.to_string(), vec![family.to_string()]))
                    .collect(),
                ..InputRule::new(Mode::Person, false)
            },
        ]);
        let with = |id, role: &str, family: &str| {
            let mut m = model(GB, &[]);
            m.id = id;
            m.detection.role = Some(role.into());
            m.detection.family = Some(family.into());
            m
        };
        let enabled = |main: &Model, all: &[Model]| -> Vec<Mode> {
            suggest(main, all, &memory(12 * GB, 32 * GB))
                .inputs
                .into_iter()
                .filter(|i| i.enabled)
                .map(|i| i.mode)
                .collect()
        };
        let encoder = with(2, "llm", "Encoder");
        let lora = with(3, "lora", "Person");
        let both = [Mode::Layout, Mode::Person];
        let mut all = vec![encoder, lora];
        assert_eq!(enabled(&main, &all), [Mode::Layout]);
        all.push(with(4, "vision_projector", "Sehen"));
        assert_eq!(enabled(&main, &all), both);

        // Versteht der Text-Encoder selbst Bilder, braucht es die Datei nicht.
        all.pop();
        all[0].detection.includes = vec!["vision_projector".into()];
        assert_eq!(enabled(&main, &all), both);

        // Der User hat das letzte Wort, in beide Richtungen.
        main.params.insert("input.layout".into(), json!("off"));
        main.params.insert("input.template".into(), json!("on"));
        assert_eq!(enabled(&main, &all), [Mode::Person, Mode::Template]);

        // Einträge aus älteren Fassungen können weiter das Übliche.
        let mut old = model(GB, &[]);
        old.kind = Kind::Video;
        old.detection.kind = Kind::Video;
        assert_eq!(enabled(&old, &[]), [Mode::Start]);
    }

    #[test]
    fn says_so_when_it_cannot_know() {
        let s = suggest(&model(GB, &[]), &[], &memory(12 * GB, 32 * GB));
        assert!(!s.params.contains_key("context"));
        assert!(s.notes.contains(&"context_unknown"));
    }

    #[test]
    fn too_large_is_only_a_label() {
        let s = suggest(&model(500 * GB, &NUMBERS), &[], &memory(12 * GB, 32 * GB));
        assert_eq!(s.estimate.fit, Fit::TooLarge);
        assert!(s.params.contains_key("context"));
    }
}
