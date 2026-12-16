//! Liest nur den Kopf einer GGUF-Datei (Metadaten und Tensor-Verzeichnis).
//! Die Gewichte selbst werden nie angefasst.

use super::{FileInfo, Format, Tensor};
use crate::error::{AppError, Result};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

// Obergrenzen schützen vor beschädigten Dateien, nicht vor großen Modellen.
const MAX_STRING: u64 = 64 * 1024 * 1024;
const MAX_ENTRIES: u64 = 1_000_000;
const MAX_ARRAY: u64 = 100_000_000;
const MAX_SHOWN_STRING: usize = 400;
const MAX_SHOWN_ARRAY: u64 = 1024;

struct Reader<R> {
    inner: R,
}

fn bad(msg: impl ToString) -> AppError {
    AppError::new("invalid_model_file", msg)
}

impl<R: Read> Reader<R> {
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut buf = [0u8; N];
        self.inner.read_exact(&mut buf).map_err(bad)?;
        Ok(buf)
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.bytes()?))
    }
    fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.bytes()?))
    }
    fn skip(&mut self, n: u64) -> Result<()> {
        let copied = std::io::copy(&mut self.inner.by_ref().take(n), &mut std::io::sink())?;
        if copied != n {
            return Err(bad("unexpected end of file"));
        }
        Ok(())
    }
    fn string(&mut self) -> Result<String> {
        let len = self.u64()?;
        if len > MAX_STRING {
            return Err(bad(format!("string length {len}")));
        }
        // take() statt Vorab-Allokation: eine falsche Länge kostet so keinen Speicher.
        let mut buf = Vec::new();
        self.inner.by_ref().take(len).read_to_end(&mut buf)?;
        if buf.len() as u64 != len {
            return Err(bad("unexpected end of file"));
        }
        Ok(String::from_utf8_lossy(&buf).into_owned())
    }
    fn scalar(&mut self, ty: u32) -> Result<Value> {
        Ok(match ty {
            0 => json!(self.bytes::<1>()?[0]),
            1 => json!(self.bytes::<1>()?[0] as i8),
            2 => json!(u16::from_le_bytes(self.bytes()?)),
            3 => json!(i16::from_le_bytes(self.bytes()?)),
            4 => json!(self.u32()?),
            5 => json!(self.u32()? as i32),
            6 => json!(f32::from_le_bytes(self.bytes()?)),
            7 => json!(self.bytes::<1>()?[0] != 0),
            8 => json!(self.string()?),
            10 => json!(self.u64()?),
            11 => json!(self.u64()? as i64),
            12 => json!(f64::from_le_bytes(self.bytes()?)),
            _ => return Err(bad(format!("unknown value type {ty}"))),
        })
    }
    fn value(&mut self, ty: u32) -> Result<Value> {
        if ty != 9 {
            return self.scalar(ty);
        }
        let inner = self.u32()?;
        let len = self.u64()?;
        if len > MAX_ARRAY {
            return Err(bad(format!("array length {len}")));
        }
        // Kurze Zahlenlisten behalten (z. B. Werte pro Schicht), den Rest überspringen.
        if inner != 8 && inner != 9 && len <= MAX_SHOWN_ARRAY {
            return (0..len).map(|_| self.scalar(inner)).collect();
        }
        match inner {
            0 | 1 | 7 => self.skip(len)?,
            2 | 3 => self.skip(len * 2)?,
            4..=6 => self.skip(len * 4)?,
            10..=12 => self.skip(len * 8)?,
            8 => {
                for _ in 0..len {
                    let n = self.u64()?;
                    if n > MAX_STRING {
                        return Err(bad(format!("string length {n}")));
                    }
                    self.skip(n)?;
                }
            }
            _ => return Err(bad("unsupported array type")),
        }
        Ok(json!(format!("[{len}]")))
    }
}

/// Bezeichnungen der GGML-Tensortypen. Unbekannte (neue) Typen bleiben als Nummer sichtbar.
fn type_name(ty: u32) -> String {
    let name = match ty {
        0 => "F32",
        1 => "F16",
        2 => "Q4_0",
        3 => "Q4_1",
        6 => "Q5_0",
        7 => "Q5_1",
        8 => "Q8_0",
        10 => "Q2_K",
        11 => "Q3_K",
        12 => "Q4_K",
        13 => "Q5_K",
        14 => "Q6_K",
        15 => "Q8_K",
        16 => "IQ2_XXS",
        17 => "IQ2_XS",
        18 => "IQ3_XXS",
        19 => "IQ1_S",
        20 => "IQ4_NL",
        21 => "IQ3_S",
        22 => "IQ2_S",
        23 => "IQ4_XS",
        29 => "IQ1_M",
        30 => "BF16",
        34 => "TQ1_0",
        35 => "TQ2_0",
        _ => return format!("Typ {ty}"),
    };
    name.into()
}

/// Übliche Bezeichnung der ganzen Datei (`general.file_type`), z. B. `Q4_K_M`.
fn file_type_name(ty: u64) -> Option<&'static str> {
    Some(match ty {
        0 => "F32",
        1 => "F16",
        2 => "Q4_0",
        3 => "Q4_1",
        7 => "Q8_0",
        8 => "Q5_0",
        9 => "Q5_1",
        10 => "Q2_K",
        11 => "Q3_K_S",
        12 => "Q3_K_M",
        13 => "Q3_K_L",
        14 => "Q4_K_S",
        15 => "Q4_K_M",
        16 => "Q5_K_S",
        17 => "Q5_K_M",
        18 => "Q6_K",
        30 => "IQ4_XS",
        32 => "BF16",
        _ => return None,
    })
}

pub fn read(path: &Path) -> Result<FileInfo> {
    parse(BufReader::with_capacity(1 << 20, File::open(path)?))
}

pub fn parse(input: impl Read) -> Result<FileInfo> {
    let mut r = Reader { inner: input };
    if &r.bytes::<4>()? != b"GGUF" {
        return Err(bad("missing GGUF signature"));
    }
    let version = r.u32()?;
    // Sehr große Werte bedeuten vertauschte Bytes (Big Endian), das liest die App nicht.
    if !(2..=0xffff).contains(&version) {
        return Err(bad(format!("unsupported GGUF version {version}")));
    }
    let tensor_count = r.u64()?;
    let kv_count = r.u64()?;
    if tensor_count > MAX_ENTRIES || kv_count > MAX_ENTRIES {
        return Err(bad("implausible entry count"));
    }

    let mut metadata = BTreeMap::new();
    for _ in 0..kv_count {
        let key = r.string()?;
        let ty = r.u32()?;
        let mut value = r.value(ty)?;
        if let Value::String(s) = &value
            && s.chars().count() > MAX_SHOWN_STRING
        {
            value = json!(s.chars().take(MAX_SHOWN_STRING).collect::<String>() + " …");
        }
        metadata.insert(key, value);
    }

    let mut tensors = Vec::new();
    let mut parameters: u64 = 0;
    let mut by_type: HashMap<u32, u64> = HashMap::new();
    for _ in 0..tensor_count {
        let name = r.string()?;
        let dims = r.u32()?;
        if dims > 8 {
            return Err(bad(format!("tensor with {dims} dimensions")));
        }
        let shape = (0..dims).map(|_| r.u64()).collect::<Result<Vec<_>>>()?;
        let count = shape.iter().fold(1u64, |a, d| a.saturating_mul(*d));
        tensors.push(Tensor { name, shape });
        let ty = r.u32()?;
        r.u64()?; // Offset
        parameters = parameters.saturating_add(count);
        *by_type.entry(ty).or_default() += count;
    }

    let text = |key: &str| metadata.get(key).and_then(Value::as_str).map(String::from);
    Ok(FileInfo {
        name: String::new(),
        format: Format::Gguf,
        architecture: text("general.architecture"),
        title: text("general.name"),
        precision: metadata
            .get("general.file_type")
            .and_then(Value::as_u64)
            .and_then(file_type_name)
            .map(String::from)
            .or_else(|| {
                let most = by_type.into_iter().max_by_key(|(_, n)| *n)?;
                Some(type_name(most.0))
            }),
        parameters,
        metadata,
        tensors,
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn put_str(out: &mut Vec<u8>, s: &str) {
        out.extend((s.len() as u64).to_le_bytes());
        out.extend(s.as_bytes());
    }

    /// Baut eine winzige, gültige GGUF-Datei.
    pub fn sample(arch: &str, numbers: &[(&str, u32)], tensors: &[&str]) -> Vec<u8> {
        let mut out = b"GGUF".to_vec();
        out.extend(3u32.to_le_bytes());
        out.extend((tensors.len() as u64).to_le_bytes());
        out.extend((numbers.len() as u64 + 2).to_le_bytes());
        put_str(&mut out, "general.architecture");
        out.extend(8u32.to_le_bytes());
        put_str(&mut out, arch);
        put_str(&mut out, "tokenizer.ggml.tokens");
        out.extend(9u32.to_le_bytes());
        out.extend(8u32.to_le_bytes());
        out.extend(2u64.to_le_bytes());
        put_str(&mut out, "a");
        put_str(&mut out, "bc");
        for (key, n) in numbers {
            put_str(&mut out, key);
            out.extend(4u32.to_le_bytes());
            out.extend(n.to_le_bytes());
        }
        for name in tensors {
            put_str(&mut out, name);
            out.extend(2u32.to_le_bytes());
            out.extend(10u64.to_le_bytes());
            out.extend(20u64.to_le_bytes());
            out.extend(8u32.to_le_bytes());
            out.extend(0u64.to_le_bytes());
        }
        out
    }

    #[test]
    fn reads_header() {
        let data = sample(
            "future-arch",
            &[("future-arch.block_count", 12)],
            &["blk.0.x"],
        );
        let info = parse(&data[..]).unwrap();
        assert_eq!(info.architecture.as_deref(), Some("future-arch"));
        assert_eq!(info.parameters, 200);
        assert_eq!(info.precision.as_deref(), Some("Q8_0"));
        assert_eq!(info.metadata["tokenizer.ggml.tokens"], "[2]");
        assert_eq!(info.number("block_count"), Some(12));
    }

    #[test]
    fn rejects_broken_files() {
        assert!(parse(&b"NOPE"[..]).is_err());
        let data = sample("x", &[("x.block_count", 1)], &["t"]);
        for cut in 0..data.len() {
            assert!(parse(&data[..cut]).is_err(), "cut at {cut}");
        }
        // Riesige Längenangabe darf keinen Speicher belegen.
        let mut huge = b"GGUF".to_vec();
        huge.extend(3u32.to_le_bytes());
        huge.extend(u64::MAX.to_le_bytes());
        huge.extend(1u64.to_le_bytes());
        assert!(parse(&huge[..]).is_err());
    }
}
