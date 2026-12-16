//! Ordnet Dateien einer Modellart zu. Das Wissen steckt in Vorlagen (JSON),
//! hier ist nur die Auswertung. Reihenfolge = Priorität, Vorlagen des Users zuerst.

use super::{FileInfo, Kind};
use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::Path;

const BUILT_IN: &str = include_str!("../../resources/templates.json");

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Template {
    pub label: String,
    pub kind: Kind,
    /// Rolle eines Einzelteils, z. B. `vae` oder `text_encoder`.
    #[serde(default)]
    pub role: Option<String>,
    /// Rollen, die dieses Modell zusätzlich braucht.
    #[serde(default)]
    pub needs: Vec<String>,
    /// Welche Dateien zu einer Rolle passen, genannt wird ihre `family`. Ohne Angabe
    /// passt jedes Teil mit dieser Rolle.
    #[serde(default)]
    pub wants: BTreeMap<String, Vec<String>>,
    /// Was diese Datei genau ist, z. B. `Qwen3 4B`. Auch Textmodelle haben eine, weil
    /// manche Bildmodelle sie als Text-Encoder brauchen. Die UI zeigt den Namen an.
    #[serde(default)]
    pub family: Option<String>,
    /// Nur bei LoRAs: Ist sie für Bild- oder für Videomodelle gemacht?
    #[serde(default)]
    pub target: Option<Kind>,
    /// Nur bei LoRAs: `family` der Modelle, zu denen sie passt.
    #[serde(default)]
    pub fits: Vec<String>,
    /// Rollen, die diese Datei gleich mit erfüllt. Manche Text-Encoder verstehen auch Bilder.
    #[serde(default)]
    pub includes: Vec<String>,
    /// Welche Bilder man diesem Modell vorgeben kann. Die erste Art ist die übliche.
    #[serde(default)]
    pub inputs: Vec<InputRule>,
    /// Startwerte zum Erzeugen, Namen wie in den Parametern des Adapters.
    #[serde(default)]
    pub defaults: Map<String, Value>,
    #[serde(rename = "match")]
    pub rule: Rule,
}

/// Was aus einem vorgegebenen Bild übernommen wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Das Video beginnt mit dem Bild.
    Start,
    /// Aufbau und Farben, das Bild dient als Ausgangspunkt.
    Layout,
    Style,
    Person,
    /// Das Modell sieht sich die Bilder an, der Prompt sagt, was damit geschieht.
    Template,
}

impl Mode {
    /// Schlüssel, unter dem der User diese Art pro Modell ein- oder ausschaltet.
    pub fn key(self) -> &'static str {
        match self {
            Mode::Start => "input.start",
            Mode::Layout => "input.layout",
            Mode::Style => "input.style",
            Mode::Person => "input.person",
            Mode::Template => "input.template",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputRule {
    pub mode: Mode,
    /// So viele Bilder nimmt das Modell höchstens an.
    #[serde(default = "one")]
    pub max: usize,
    /// Zusätzliche Dateien: Rolle und passende `family`. Ohne Angabe geht es auch ohne sie.
    #[serde(default)]
    pub needs: BTreeMap<String, Vec<String>>,
    /// Die App bietet es nicht von allein an, weil sich nicht erkennen lässt, ob es geht.
    #[serde(default)]
    pub manual: bool,
    /// Ablauf, den nur ein eigenes Skript der Engine kann.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    /// Geht nur, wenn einer dieser Textteile im Dateinamen steht. Manche Fassungen eines
    /// Modells sind innen gleich gebaut, der Name ist dann der einzige Hinweis.
    #[serde(default, skip_serializing)]
    pub names: Vec<String>,
    #[serde(default, skip_serializing)]
    pub without_names: Vec<String>,
}

fn one() -> usize {
    1
}

impl InputRule {
    pub fn new(mode: Mode, manual: bool) -> Self {
        Self {
            mode,
            max: if mode == Mode::Template { 4 } else { 1 },
            needs: BTreeMap::new(),
            manual,
            script: None,
            names: vec![],
            without_names: vec![],
        }
    }

    fn for_file(&self, name: &str) -> Self {
        let has = |part: &String| name.contains(part.as_str());
        let fits = (self.names.is_empty() || self.names.iter().any(has))
            && !self.without_names.iter().any(has);
        Self {
            manual: self.manual || !fits,
            names: vec![],
            without_names: vec![],
            ..self.clone()
        }
    }
}

/// Woran man erkennt, dass ein Teil schon im Modell steckt. Das ist eine
/// Verpackungskonvention für Tensornamen und gilt unabhängig vom Modell.
const INCLUDED: &[(&str, &[&str])] = &[
    ("vae", &["first_stage_model.", "vae."]),
    ("text_encoder", ENCODERS),
    ("llm", ENCODERS),
    ("clip_l", ENCODERS),
    ("clip_g", ENCODERS),
];
const ENCODERS: &[&str] = &[
    "text_encoders.",
    "cond_stage_model.",
    "conditioner.embedders.",
];

fn included(info: &FileInfo, role: &str) -> bool {
    INCLUDED
        .iter()
        .filter(|(r, _)| *r == role)
        .flat_map(|(_, prefixes)| *prefixes)
        .any(|p| info.tensors.iter().any(|t| t.name.starts_with(p)))
}

/// Alle angegebenen Bedingungen müssen zutreffen.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Rule {
    /// Eine dieser Architekturen steht in der Datei.
    pub architecture: Vec<String>,
    /// Jeder dieser Textteile kommt in irgendeinem Tensornamen vor.
    pub tensors: Vec<String>,
    /// Mindestens einer dieser Textteile kommt in einem Tensornamen vor.
    pub any_tensors: Vec<String>,
    /// Einer dieser Textteile steht im Dateinamen, klein geschrieben.
    pub names: Vec<String>,
    /// Keiner dieser Textteile kommt in einem Tensornamen vor.
    pub without_tensors: Vec<String>,
    /// Die Maße unterscheiden gleich benannte Bauarten: Zu jedem Textteil gibt es einen
    /// Tensor, der ihn im Namen trägt und alle diese Maße hat, egal in welcher Reihenfolge.
    pub sizes: BTreeMap<String, Vec<u64>>,
    /// Diese Metadaten existieren. `{arch}` steht für die Architektur der Datei.
    pub metadata: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Detection {
    pub kind: Kind,
    pub role: Option<String>,
    pub label: Option<String>,
    pub needs: Vec<String>,
    // Die folgenden Angaben fehlen bei Einträgen aus älteren Fassungen.
    #[serde(default)]
    pub wants: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub family: Option<String>,
    /// Mindestens ein Teil steckt schon in der Modelldatei.
    #[serde(default)]
    pub bundled: bool,
    #[serde(default)]
    pub target: Option<Kind>,
    #[serde(default)]
    pub fits: Vec<String>,
    #[serde(default)]
    pub includes: Vec<String>,
    /// `None` bei Einträgen aus älteren Fassungen, dann gilt das Übliche.
    #[serde(default)]
    pub inputs: Option<Vec<InputRule>>,
    /// Fehlt bei Einträgen, die vor der Videofunktion eingelesen wurden.
    #[serde(default)]
    pub defaults: Map<String, Value>,
}

impl Rule {
    fn matches(&self, info: &FileInfo) -> bool {
        let arch = info.architecture.as_deref().unwrap_or("");
        let has = |part: &String| info.tensors.iter().any(|t| t.name.contains(part.as_str()));
        let empty = self.architecture.is_empty()
            && self.tensors.is_empty()
            && self.any_tensors.is_empty()
            && self.metadata.is_empty()
            && self.sizes.is_empty();
        !empty
            && (self.architecture.is_empty()
                || self
                    .architecture
                    .iter()
                    .any(|a| a.eq_ignore_ascii_case(arch)))
            && self.tensors.iter().all(has)
            && (self.any_tensors.is_empty() || self.any_tensors.iter().any(has))
            && (self.names.is_empty() || self.names.iter().any(|n| info.name.contains(n)))
            && !self.without_tensors.iter().any(has)
            && self.sizes.iter().all(|(part, sizes)| {
                info.tensors
                    .iter()
                    .any(|t| t.name.contains(part) && sizes.iter().all(|n| t.shape.contains(n)))
            })
            && self
                .metadata
                .iter()
                .all(|k| info.metadata.contains_key(&k.replace("{arch}", arch)))
    }
}

pub fn load_templates(user_file: &Path) -> Result<Vec<Template>> {
    let mut all: Vec<Template> = Vec::new();
    if user_file.exists() {
        let text = std::fs::read_to_string(user_file)?;
        all = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|e| AppError::new("invalid_templates", e))?;
    }
    all.extend(serde_json::from_str::<Vec<Template>>(BUILT_IN)?);
    Ok(all)
}

pub fn detect(info: &FileInfo, templates: &[Template]) -> Detection {
    match templates.iter().find(|t| t.rule.matches(info)) {
        Some(t) => Detection {
            kind: t.kind,
            role: t.role.clone(),
            label: Some(t.label.clone()),
            needs: t
                .needs
                .iter()
                .filter(|role| !included(info, role))
                .cloned()
                .collect(),
            wants: t.wants.clone(),
            family: t.family.clone(),
            bundled: t.needs.iter().any(|role| included(info, role)),
            target: t.target,
            fits: t.fits.clone(),
            includes: t.includes.clone(),
            inputs: Some(t.inputs.iter().map(|i| i.for_file(&info.name)).collect()),
            defaults: t.defaults.clone(),
        },
        None => Detection {
            kind: Kind::Unknown,
            role: None,
            label: None,
            needs: vec![],
            wants: BTreeMap::new(),
            family: None,
            bundled: false,
            target: None,
            fits: vec![],
            includes: vec![],
            inputs: None,
            defaults: Map::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{gguf, safetensors};

    fn built_in() -> Vec<Template> {
        load_templates(Path::new("does-not-exist")).unwrap()
    }

    fn by_tensors(names: &[&str]) -> Detection {
        let tensors: Vec<(&str, &[u64])> = names.iter().map(|n| (*n, &[1][..])).collect();
        by_shapes(&tensors)
    }

    fn by_shapes(tensors: &[(&str, &[u64])]) -> Detection {
        let body: Vec<String> = tensors
            .iter()
            .map(|(n, shape)| {
                format!(r#""{n}":{{"dtype":"F16","shape":{shape:?},"data_offsets":[0,2]}}"#)
            })
            .collect();
        let data = safetensors::tests::sample(&format!("{{{}}}", body.join(",")));
        detect(&safetensors::parse(&data[..]).unwrap(), &built_in())
    }

    #[test]
    fn unknown_language_model_is_still_text() {
        let data = gguf::tests::sample(
            "brand-new-2030",
            &[
                ("brand-new-2030.block_count", 4),
                ("brand-new-2030.context_length", 4096),
            ],
            &["token_embd.weight"],
        );
        let info = gguf::parse(&data[..]).unwrap();
        assert_eq!(detect(&info, &built_in()).kind, Kind::Text);
    }

    #[test]
    fn recognises_diffusion_and_parts() {
        let image = by_tensors(&["double_blocks.0.img_attn.qkv.weight", "img_in.weight"]);
        assert_eq!(image.kind, Kind::Image);
        assert!(image.needs.contains(&"vae".to_string()));
        let complete = by_tensors(&["double_blocks.0.img_attn.qkv.weight", "vae.decoder.x"]);
        assert_eq!(complete.needs, ["clip_l", "text_encoder"]);
        assert!(complete.bundled && !image.bundled);
        let vae = by_tensors(&["decoder.conv_in.weight", "encoder.conv_in.weight"]);
        assert_eq!(vae.role.as_deref(), Some("vae"));
        let lora = by_tensors(&["double_blocks.0.img_attn.qkv.lora_A.weight"]);
        assert_eq!(lora.role.as_deref(), Some("lora"));
    }

    #[test]
    fn recognises_minimax_h3_and_its_parts() {
        let main = by_tensors(&["video_patch_proj.weight", "audio_patch_proj.weight"]);
        assert_eq!(main.kind, Kind::Video);
        assert_eq!(main.needs, ["llm", "vae", "audio_vae"]);
        assert_eq!(main.defaults["fps"], 24);
        let role = |names: &[&str]| by_tensors(names).role;
        let encoder = [
            "model.layers.0.self_attn.q_proj.weight",
            "model.embed_tokens.weight",
            "visual.deepstack_merger_list.0.norm.weight",
        ];
        assert_eq!(role(&encoder).as_deref(), Some("llm"));
        // Dieses Format liest die Engine nicht, also nicht als passendes Teil anbieten.
        let nvfp4 = [&encoder[..], &["model.layers.0.mlp.up_proj.weight_scale_2"]].concat();
        assert_eq!(role(&nvfp4).as_deref(), Some("unsupported"));
        let video = role(&[
            "decoder.register_tokens",
            "encoder.down.0.x",
            "latents_mean",
        ]);
        assert_eq!(video.as_deref(), Some("vae"));
        let audio = role(&["dec_in_proj.weight", "decoder.conv_pre.weight"]);
        assert_eq!(audio.as_deref(), Some("audio_vae"));
        let lora = role(&["diffusion_model.blocks.0.attn.qkv_proj.lora_A.weight"]);
        assert_eq!(lora.as_deref(), Some("lora"));
    }

    #[test]
    fn sizes_tell_parts_with_equal_names_apart() {
        let family = |tensors: &[(&str, &[u64])]| by_shapes(tensors).family.unwrap();
        let conv = "decoder.conv_in.weight";
        assert_eq!(family(&[(conv, &[512, 4, 3, 3])]), "SD-VAE");
        assert_eq!(family(&[(conv, &[512, 16, 3, 3])]), "Flux-VAE");
        assert_eq!(family(&[(conv, &[512, 32, 3, 3])]), "Flux.2-VAE");
        let clip = "text_model.encoder.layers.0.layer_norm1.weight";
        let words = "text_model.embeddings.token_embedding.weight";
        assert_eq!(family(&[(clip, &[1]), (words, &[49408, 768])]), "CLIP-L");
        assert_eq!(family(&[(clip, &[1]), (words, &[49408, 1280])]), "CLIP-G");
        let t5 = "encoder.block.0.layer.0.SelfAttention.k.weight";
        let shared = "shared.weight";
        assert_eq!(family(&[(t5, &[1]), (shared, &[32128, 4096])]), "T5-XXL");
        assert_eq!(family(&[(t5, &[1]), (shared, &[256384, 4096])]), "UMT5-XXL");
        // Ein Textmodell bleibt eins, auch wenn es als Text-Encoder taugt.
        let text = by_shapes(&[
            ("model.layers.0.self_attn.q_norm.weight", &[128]),
            ("model.embed_tokens.weight", &[151936, 2560]),
        ]);
        assert_eq!((text.kind, text.role), (Kind::Text, None));
        assert_eq!(text.family.as_deref(), Some("Qwen3 4B"));
    }

    #[test]
    fn image_models_name_their_parts() {
        let z = by_tensors(&["cap_embedder.1.weight", "x_pad_token"]);
        assert_eq!(
            (z.kind, z.defaults["steps"].as_u64()),
            (Kind::Image, Some(8))
        );
        assert_eq!(z.wants["llm"], ["Qwen3 4B"]);
        let krea = by_tensors(&["txtfusion.projector.weight"]);
        assert_eq!(krea.wants["vae"], ["Wan-2.1-VAE"]);
        let klein = by_shapes(&[
            ("double_blocks.0.img_attn.qkv.weight", &[1]),
            ("double_stream_modulation_img.lin.weight", &[1]),
            ("txt_in.weight", &[3072, 7680]),
        ]);
        assert_eq!(klein.wants["llm"], ["Qwen3 4B"]);
    }

    /// Ein Tippfehler bei `wants` würde still dazu führen, dass kein Teil mehr passt.
    #[test]
    fn every_wanted_family_exists() {
        let templates = built_in();
        for t in &templates {
            for (role, families) in &t.wants {
                assert!(t.needs.contains(role), "{}: {role}", t.label);
                for family in families {
                    let known = templates.iter().any(|o| o.family.as_ref() == Some(family));
                    assert!(known, "{}: {family}", t.label);
                }
            }
            for family in t
                .fits
                .iter()
                .chain(t.inputs.iter().flat_map(|i| i.needs.values().flatten()))
            {
                let known = templates.iter().any(|o| o.family.as_ref() == Some(family));
                assert!(known, "{}: {family}", t.label);
            }
        }
    }

    #[test]
    fn loras_tell_what_they_are_for() {
        let lora = |tensors: &[(&str, &[u64])]| {
            let d = by_shapes(tensors);
            assert_eq!(d.role.as_deref(), Some("lora"), "{tensors:?}");
            (d.target, d.fits.first().cloned().unwrap_or_default())
        };
        let image = |family: &str| (Some(Kind::Image), family.to_string());
        let video = |family: &str| (Some(Kind::Video), family.to_string());
        let krea = "diffusion_model.blocks.0.attn.wq.lora_A.weight";
        assert_eq!(lora(&[(krea, &[64, 6144])]), image("Krea 2"));
        let krea = "lora_unet_blocks_0_attn_wq.lora_down.weight";
        assert_eq!(lora(&[(krea, &[64, 6144])]), image("Krea 2"));
        let z = "diffusion_model.layers.0.attention.to_q.lora_A.weight";
        assert_eq!(lora(&[(z, &[16, 3840])]), image("Z-Image"));
        let h3 = "diffusion_model.blocks.0.attn.qkv_proj.lora_A.weight";
        assert_eq!(lora(&[(h3, &[16, 5376])]), video("MiniMax-H3"));
        let wan = "lora_unet__blocks_0_cross_attn_k.lora_down.weight";
        assert_eq!(lora(&[(wan, &[128, 5120])]), video("Wan"));
        let sdxl = "lora_unet_input_blocks_4_1_transformer_blocks_0_attn2_to_k.lora_down.weight";
        assert_eq!(lora(&[(sdxl, &[32, 2048])]), image("SDXL"));
        let new = "brand.new.0.lora_A.weight";
        assert_eq!(lora(&[(new, &[8, 99])]), (None, String::new()));
    }

    #[test]
    fn file_names_help_where_tensors_do_not() {
        let mut info = safetensors::parse(
            &safetensors::tests::sample(
                r#"{"blocks.0.attn.wq.lora_A.weight":{"dtype":"F16","shape":[64,6144],"data_offsets":[0,2]}}"#,
            )[..],
        )
        .unwrap();
        let family = |info: &FileInfo| detect(info, &built_in()).family;
        assert_eq!(family(&info), None);
        info.name = "krea2_identity_edit_v1_1_r128.safetensors".into();
        assert_eq!(family(&info).as_deref(), Some("Krea 2 Person-LoRA"));
        info.name = "krea2_style_reference.safetensors".into();
        assert_eq!(family(&info).as_deref(), Some("Krea 2 Stil-LoRA"));

        let mut info = safetensors::parse(
            &safetensors::tests::sample(
                r#"{"video_patch_proj.w":{"dtype":"F16","shape":[1],"data_offsets":[0,2]},"audio_patch_proj.w":{"dtype":"F16","shape":[1],"data_offsets":[0,2]}}"#,
            )[..],
        )
        .unwrap();
        let start = |info: &FileInfo| detect(info, &built_in()).inputs.unwrap()[0].manual;
        assert!(!start(&info));
        info.name = "minimax_h3_ref2va.safetensors".into();
        assert!(start(&info));
    }

    #[test]
    fn unknown_stays_unknown() {
        assert_eq!(by_tensors(&["something.else"]).kind, Kind::Unknown);
    }

    #[test]
    fn user_templates_win() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("templates.json");
        std::fs::write(
            &file,
            r#"[{"label":"Meins","kind":"video","match":{"tensors":["something."]}}]"#,
        )
        .unwrap();
        let templates = load_templates(&file).unwrap();
        let data = safetensors::tests::sample(
            r#"{"something.else":{"dtype":"F16","shape":[1],"data_offsets":[0,2]}}"#,
        );
        let d = detect(&safetensors::parse(&data[..]).unwrap(), &templates);
        assert_eq!((d.kind, d.label.as_deref()), (Kind::Video, Some("Meins")));
        std::fs::write(&file, "kaputt").unwrap();
        assert_eq!(load_templates(&file).unwrap_err().code, "invalid_templates");
    }
}
