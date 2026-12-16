//! Ordnet Dateien einer Modellart zu. Das Wissen steckt in Vorlagen (JSON),
//! hier ist nur die Auswertung. Reihenfolge = Priorität, Vorlagen des Users zuerst.

use super::{FileInfo, Kind};
use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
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
    /// Startwerte zum Erzeugen, Namen wie in den Parametern des Adapters.
    #[serde(default)]
    pub defaults: Map<String, Value>,
    #[serde(rename = "match")]
    pub rule: Rule,
}

/// Woran man erkennt, dass ein Teil schon im Modell steckt. Das ist eine
/// Verpackungskonvention für Tensornamen und gilt unabhängig vom Modell.
const INCLUDED: &[(&str, &[&str])] = &[
    ("vae", &["first_stage_model.", "vae."]),
    (
        "text_encoder",
        &[
            "text_encoders.",
            "cond_stage_model.",
            "conditioner.embedders.",
        ],
    ),
];

fn included(info: &FileInfo, role: &str) -> bool {
    INCLUDED
        .iter()
        .filter(|(r, _)| *r == role)
        .flat_map(|(_, prefixes)| *prefixes)
        .any(|p| info.tensors.iter().any(|t| t.starts_with(p)))
}

/// Alle angegebenen Bedingungen müssen zutreffen.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Rule {
    /// Eine dieser Architekturen steht in der Datei.
    pub architecture: Vec<String>,
    /// Jeder dieser Textteile kommt in irgendeinem Tensornamen vor.
    pub tensors: Vec<String>,
    /// Keiner dieser Textteile kommt in einem Tensornamen vor.
    pub without_tensors: Vec<String>,
    /// Diese Metadaten existieren. `{arch}` steht für die Architektur der Datei.
    pub metadata: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Detection {
    pub kind: Kind,
    pub role: Option<String>,
    pub label: Option<String>,
    pub needs: Vec<String>,
    /// Fehlt bei Einträgen, die vor der Videofunktion eingelesen wurden.
    #[serde(default)]
    pub defaults: Map<String, Value>,
}

impl Rule {
    fn matches(&self, info: &FileInfo) -> bool {
        let arch = info.architecture.as_deref().unwrap_or("");
        let has = |part: &String| info.tensors.iter().any(|t| t.contains(part.as_str()));
        let empty =
            self.architecture.is_empty() && self.tensors.is_empty() && self.metadata.is_empty();
        !empty
            && (self.architecture.is_empty()
                || self
                    .architecture
                    .iter()
                    .any(|a| a.eq_ignore_ascii_case(arch)))
            && self.tensors.iter().all(has)
            && !self.without_tensors.iter().any(has)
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
            defaults: t.defaults.clone(),
        },
        None => Detection {
            kind: Kind::Unknown,
            role: None,
            label: None,
            needs: vec![],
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
        let body: Vec<String> = names
            .iter()
            .map(|n| format!(r#""{n}":{{"dtype":"F16","shape":[1],"data_offsets":[0,2]}}"#))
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
        assert_eq!(complete.needs, ["text_encoder"]);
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
