pub mod detect;
pub mod gguf;
pub mod registry;
pub mod safetensors;
pub mod suggest;

use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Gguf,
    Safetensors,
}

/// Wofür ein Modell da ist. `Component` sind Teile, die allein nichts erzeugen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Text,
    Image,
    Video,
    Component,
    Unknown,
}

/// Name und Maße eines Gewichts. Die Reihenfolge der Maße hängt vom Format ab.
#[derive(Debug, Clone, PartialEq)]
pub struct Tensor {
    pub name: String,
    pub shape: Vec<u64>,
}

/// Was die Datei über sich selbst verrät, unabhängig vom Format.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub format: Format,
    pub architecture: Option<String>,
    pub title: Option<String>,
    pub precision: Option<String>,
    pub parameters: u64,
    pub metadata: BTreeMap<String, Value>,
    /// Nur für die Erkennung nötig, wird nicht gespeichert.
    #[serde(skip)]
    pub tensors: Vec<Tensor>,
    /// Dateiname in Kleinbuchstaben, ebenfalls nur für die Erkennung.
    #[serde(skip)]
    pub name: String,
}

impl FileInfo {
    /// Liest `<architektur>.<key>`, ohne die Architektur kennen zu müssen.
    pub fn arch_value(&self, key: &str) -> Option<&Value> {
        let arch = self.architecture.as_deref()?;
        self.metadata.get(&format!("{arch}.{key}"))
    }
    pub fn number(&self, key: &str) -> Option<u64> {
        self.arch_value(key)?.as_u64()
    }
}

pub fn read_file(path: &Path) -> Result<FileInfo> {
    let mut info = match path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .as_deref()
    {
        Some("gguf") => gguf::read(path),
        Some("safetensors") => safetensors::read(path),
        _ => Err(AppError::new("unsupported_format", path.display())),
    }?;
    info.name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    Ok(info)
}
