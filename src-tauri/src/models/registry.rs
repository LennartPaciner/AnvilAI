//! Verzeichnis der bekannten Modelle. Modelldateien werden ausschließlich gelesen.

use super::detect::{Detection, Template, detect};
use super::{FileInfo, Kind, read_file};
use crate::error::{AppError, Result};
use rusqlite::{Connection, OptionalExtension, Row};
use serde::Serialize;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

const MAX_DEPTH: usize = 12;

#[derive(Debug, Clone, Serialize)]
pub struct Model {
    pub id: i64,
    pub path: String,
    pub folder_id: Option<i64>,
    pub name: String,
    pub size: u64,
    pub info: FileInfo,
    pub detection: Detection,
    pub kind_override: Option<Kind>,
    /// Geltende Art: Wahl des Users, sonst Erkennung.
    pub kind: Kind,
    /// Nur vom User gesetzte Werte, nie Vorschläge.
    pub params: Map<String, Value>,
    pub missing: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Folder {
    pub id: i64,
    pub path: String,
}

#[derive(Debug, Serialize)]
pub struct Unreadable {
    pub path: String,
    pub error: AppError,
}

#[derive(Debug, Default, Serialize)]
pub struct ScanReport {
    pub found: usize,
    pub unreadable: Vec<Unreadable>,
}

struct Scanned {
    path: PathBuf,
    folder_id: Option<i64>,
    size: u64,
    info: FileInfo,
    detection: Detection,
}

fn json_col<T: serde::de::DeserializeOwned>(row: &Row, name: &str) -> rusqlite::Result<T> {
    let text: String = row.get(name)?;
    serde_json::from_str(&text).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    })
}

fn to_model(row: &Row) -> rusqlite::Result<Model> {
    let detection: Detection = json_col(row, "detection")?;
    let kind_override: Option<Kind> = row
        .get::<_, Option<String>>("kind_override")?
        .and_then(|k| serde_json::from_value(k.into()).ok());
    Ok(Model {
        id: row.get("id")?,
        path: row.get("path")?,
        folder_id: row.get("folder_id")?,
        name: row.get("name")?,
        size: row.get::<_, i64>("size")? as u64,
        info: json_col(row, "info")?,
        kind: kind_override.unwrap_or(detection.kind),
        detection,
        kind_override,
        params: json_col(row, "params")?,
        missing: row.get("missing")?,
    })
}

pub fn list(db: &Connection) -> Result<Vec<Model>> {
    let mut stmt = db.prepare("SELECT * FROM models ORDER BY name COLLATE NOCASE")?;
    Ok(stmt
        .query_map([], to_model)?
        .collect::<std::result::Result<_, _>>()?)
}

pub fn get(db: &Connection, id: i64) -> Result<Model> {
    db.query_row("SELECT * FROM models WHERE id = ?1", [id], to_model)
        .optional()?
        .ok_or_else(|| AppError::new("model_not_found", id))
}

pub fn folders(db: &Connection) -> Result<Vec<Folder>> {
    let mut stmt = db.prepare("SELECT id, path FROM folders ORDER BY path COLLATE NOCASE")?;
    let rows = stmt.query_map([], |r| {
        Ok(Folder {
            id: r.get(0)?,
            path: r.get(1)?,
        })
    })?;
    Ok(rows.collect::<std::result::Result<_, _>>()?)
}

pub fn add_folder(db: &Connection, path: &Path) -> Result<()> {
    if !path.is_dir() {
        return Err(AppError::new("folder_not_found", path.display()));
    }
    db.execute(
        "INSERT OR IGNORE INTO folders (path) VALUES (?1)",
        [path.to_string_lossy()],
    )?;
    Ok(())
}

pub fn remove_folder(db: &Connection, id: i64) -> Result<()> {
    db.execute("DELETE FROM folders WHERE id = ?1", [id])?;
    Ok(())
}

/// Entfernt nur den Eintrag, nie die Datei.
pub fn remove(db: &Connection, id: i64) -> Result<()> {
    db.execute("DELETE FROM models WHERE id = ?1", [id])?;
    Ok(())
}

pub fn set_kind(db: &Connection, id: i64, kind: Option<Kind>) -> Result<()> {
    let text = kind.map(|k| {
        serde_json::to_value(k)
            .unwrap()
            .as_str()
            .unwrap()
            .to_string()
    });
    db.execute(
        "UPDATE models SET kind_override = ?2 WHERE id = ?1",
        (id, text),
    )?;
    Ok(())
}

pub fn set_params(db: &Connection, id: i64, params: &Map<String, Value>) -> Result<()> {
    db.execute(
        "UPDATE models SET params = ?2 WHERE id = ?1",
        (id, serde_json::to_string(params)?),
    )?;
    Ok(())
}

/// `name-00002-of-00005` → ("name", 2, 5)
fn shard(stem: &str) -> Option<(&str, u32, u32)> {
    let (rest, total) = stem.rsplit_once("-of-")?;
    let (base, index) = rest.rsplit_once('-')?;
    Some((base, index.parse().ok()?, total.parse().ok()?))
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into()
}

/// Liest eine Datei und, falls das Modell geteilt ist, alle zugehörigen Teile.
fn read_model(path: &Path) -> Result<(FileInfo, u64)> {
    let mut info = read_file(path)?;
    let mut size = std::fs::metadata(path)?.len();
    let name = stem(path);
    if let Some((base, 1, total)) = shard(&name) {
        let width = name.len() - name.rfind('-').unwrap() - 1;
        let ext = path.extension().unwrap_or_default().to_string_lossy();
        for i in 2..=total {
            let part = path.with_file_name(format!("{base}-{i:0width$}-of-{total:0width$}.{ext}"));
            if !part.is_file() {
                return Err(AppError::new("missing_shard", part.display()));
            }
            let more = read_file(&part)?;
            info.parameters += more.parameters;
            info.tensors.extend(more.tensors);
            size += std::fs::metadata(&part)?.len();
        }
    }
    Ok((info, size))
}

fn collect(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    // Nicht lesbare Unterordner überspringen, statt den ganzen Scan abzubrechen.
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ty) = entry.file_type() else { continue };
        if ty.is_dir() {
            if depth < MAX_DEPTH {
                collect(&path, depth + 1, out);
            }
            continue;
        }
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase());
        let first = !matches!(shard(&stem(&path)), Some((_, i, _)) if i != 1);
        if matches!(ext.as_deref(), Some("gguf" | "safetensors")) && first && path.is_file() {
            out.push(path);
        }
    }
}

fn store(db: &Connection, s: &Scanned) -> Result<i64> {
    let file = stem(&s.path);
    let name = shard(&file).map_or(file.as_str(), |x| x.0);
    // Eigene Einstellungen (Art, Parameter) bleiben beim erneuten Einlesen erhalten.
    Ok(db.query_row(
        "INSERT INTO models (path, folder_id, name, size, info, detection)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(path) DO UPDATE SET
            folder_id = COALESCE(excluded.folder_id, folder_id), name = excluded.name,
            size = excluded.size, info = excluded.info,
            detection = excluded.detection, missing = 0
         RETURNING id",
        (
            s.path.to_string_lossy(),
            s.folder_id,
            name,
            s.size as i64,
            serde_json::to_string(&s.info)?,
            serde_json::to_string(&s.detection)?,
        ),
        |r| r.get(0),
    )?)
}

pub fn add_file(db: &Connection, path: &Path, templates: &[Template]) -> Result<i64> {
    let (info, size) = read_model(path)?;
    store(
        db,
        &Scanned {
            path: path.into(),
            folder_id: None,
            size,
            detection: detect(&info, templates),
            info,
        },
    )
}

pub fn scan(db: &mut Connection, templates: &[Template]) -> Result<ScanReport> {
    let mut report = ScanReport::default();
    let mut scanned = Vec::new();
    for folder in folders(db)? {
        let mut files = Vec::new();
        collect(Path::new(&folder.path), 0, &mut files);
        for path in files {
            match read_model(&path) {
                Ok((info, size)) => scanned.push(Scanned {
                    detection: detect(&info, templates),
                    folder_id: Some(folder.id),
                    path,
                    size,
                    info,
                }),
                Err(error) => report.unreadable.push(Unreadable {
                    path: path.to_string_lossy().into(),
                    error,
                }),
            }
        }
    }
    report.found = scanned.len();
    let known = list(db)?;
    let tx = db.transaction()?;
    for model in known {
        tx.execute(
            "UPDATE models SET missing = ?2 WHERE id = ?1",
            (model.id, !Path::new(&model.path).is_file()),
        )?;
    }
    for s in &scanned {
        store(&tx, s)?;
    }
    tx.commit()?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{detect::load_templates, gguf::tests::sample};

    #[test]
    fn scan_keeps_user_choices_and_marks_missing() {
        let dir = tempfile::tempdir().unwrap();
        let models = dir.path().join("models/sub");
        std::fs::create_dir_all(&models).unwrap();
        let file = models.join("a.gguf");
        let numbers = [("x.block_count", 2), ("x.context_length", 512)];
        std::fs::write(&file, sample("x", &numbers, &["t"])).unwrap();
        std::fs::write(models.join("broken.gguf"), b"nope").unwrap();
        std::fs::write(
            models.join("s-00001-of-00002.gguf"),
            sample("x", &numbers, &["t"]),
        )
        .unwrap();
        std::fs::write(
            models.join("s-00002-of-00002.gguf"),
            sample("x", &[], &["u"]),
        )
        .unwrap();
        let templates = load_templates(Path::new("-")).unwrap();
        let mut db = crate::db::open(&dir.path().join("t.db")).unwrap();

        add_folder(&db, &dir.path().join("models")).unwrap();
        let report = scan(&mut db, &templates).unwrap();
        assert_eq!((report.found, report.unreadable.len()), (2, 1));
        let all = list(&db).unwrap();
        assert_eq!(all[1].name, "s");
        assert_eq!(all[1].info.parameters, 400);

        let id = all[0].id;
        set_kind(&db, id, Some(Kind::Video)).unwrap();
        let mut params = Map::new();
        params.insert("context".into(), 99.into());
        set_params(&db, id, &params).unwrap();
        scan(&mut db, &templates).unwrap();
        let model = get(&db, id).unwrap();
        assert_eq!(
            (model.kind, model.detection.kind),
            (Kind::Video, Kind::Text)
        );
        assert_eq!(model.params["context"], 99);

        std::fs::remove_file(&file).unwrap();
        scan(&mut db, &templates).unwrap();
        assert!(get(&db, id).unwrap().missing);
        remove_folder(&db, all[0].folder_id.unwrap()).unwrap();
        assert!(list(&db).unwrap().is_empty());
    }
}
