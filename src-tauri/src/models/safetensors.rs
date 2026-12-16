//! Liest den JSON-Kopf einer safetensors-Datei. Es wird nie Code ausgeführt.

use super::{FileInfo, Format, Tensor};
use crate::error::{AppError, Result};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

const MAX_HEADER: u64 = 200 * 1024 * 1024;

pub fn read(path: &Path) -> Result<FileInfo> {
    parse(BufReader::new(File::open(path)?))
}

pub fn parse(mut input: impl Read) -> Result<FileInfo> {
    let bad = |m: String| AppError::new("invalid_model_file", m);
    let mut len = [0u8; 8];
    input.read_exact(&mut len).map_err(|e| bad(e.to_string()))?;
    let len = u64::from_le_bytes(len);
    if len > MAX_HEADER {
        return Err(bad(format!("header length {len}")));
    }
    let header: Map<String, Value> =
        serde_json::from_reader(input.take(len)).map_err(|e| bad(e.to_string()))?;

    let mut metadata = BTreeMap::new();
    let mut tensors = Vec::new();
    let mut parameters: u64 = 0;
    let mut by_type: HashMap<String, u64> = HashMap::new();
    for (name, value) in header {
        if name == "__metadata__" {
            if let Value::Object(m) = value {
                for (k, v) in m {
                    let short = match v.as_str() {
                        Some(s) if s.chars().count() > 400 => {
                            Value::from(s.chars().take(400).collect::<String>() + " …")
                        }
                        _ => v,
                    };
                    metadata.insert(k, short);
                }
            }
            continue;
        }
        let shape: Vec<u64> = value["shape"]
            .as_array()
            .ok_or_else(|| bad(format!("tensor {name} has no shape")))?
            .iter()
            .map(|d| d.as_u64().unwrap_or(0))
            .collect();
        let count = shape.iter().fold(1u64, |a, d| a.saturating_mul(*d));
        parameters = parameters.saturating_add(count);
        let dtype = value["dtype"].as_str().unwrap_or("?").to_string();
        *by_type.entry(dtype).or_default() += count;
        tensors.push(Tensor { name, shape });
    }

    let text = |key: &str| metadata.get(key).and_then(Value::as_str).map(String::from);
    Ok(FileInfo {
        name: String::new(),
        format: Format::Safetensors,
        architecture: text("modelspec.architecture"),
        title: text("modelspec.title"),
        precision: by_type.into_iter().max_by_key(|(_, n)| *n).map(|x| x.0),
        parameters,
        metadata,
        tensors,
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn sample(json: &str) -> Vec<u8> {
        let mut out = (json.len() as u64).to_le_bytes().to_vec();
        out.extend(json.as_bytes());
        out
    }

    #[test]
    fn reads_header() {
        let data = sample(
            r#"{"__metadata__":{"modelspec.title":"T"},"a.b":{"dtype":"F16","shape":[4,5],"data_offsets":[0,40]}}"#,
        );
        let info = parse(&data[..]).unwrap();
        assert_eq!(info.parameters, 20);
        assert_eq!(info.title.as_deref(), Some("T"));
        assert_eq!(info.precision.as_deref(), Some("F16"));
        assert_eq!(info.tensors[0].name, "a.b");
        assert_eq!(info.tensors[0].shape, [4, 5]);
    }

    #[test]
    fn rejects_broken_files() {
        assert!(parse(&b"123"[..]).is_err());
        assert!(parse(&u64::MAX.to_le_bytes()[..]).is_err());
        assert!(parse(&sample("[]")[..]).is_err());
    }
}
