use crate::error::{AppError, Result};
use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;
use std::path::Path;

/// Jede Änderung am Schema kommt als neuer Eintrag ans Ende. Bestehende nie ändern.
const MIGRATIONS: &[&str] = &["
    CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
    CREATE TABLE folders (
        id INTEGER PRIMARY KEY,
        path TEXT NOT NULL UNIQUE COLLATE NOCASE
    );
    CREATE TABLE models (
        id INTEGER PRIMARY KEY,
        path TEXT NOT NULL UNIQUE COLLATE NOCASE,
        folder_id INTEGER REFERENCES folders(id) ON DELETE CASCADE,
        name TEXT NOT NULL,
        size INTEGER NOT NULL,
        info TEXT NOT NULL,
        detection TEXT NOT NULL,
        kind_override TEXT,
        params TEXT NOT NULL DEFAULT '{}',
        missing INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE engines (
        id INTEGER PRIMARY KEY,
        adapter TEXT NOT NULL,
        path TEXT NOT NULL UNIQUE COLLATE NOCASE,
        version TEXT NOT NULL,
        active INTEGER NOT NULL DEFAULT 0
    );
"];

pub fn open(path: &Path) -> Result<Connection> {
    let mut db = Connection::open(path)?;
    db.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")?;
    let version: usize = db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? as usize;
    if version > MIGRATIONS.len() {
        return Err(AppError::new("database_too_new", version));
    }
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(version) {
        let tx = db.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (i + 1) as i64)?;
        tx.commit()?;
    }
    Ok(db)
}

pub fn get_setting(db: &Connection, key: &str) -> Result<Option<Value>> {
    let text: Option<String> = db
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
            r.get(0)
        })
        .optional()?;
    Ok(text.map(|t| serde_json::from_str(&t)).transpose()?)
}

pub fn set_setting(db: &Connection, key: &str, value: &Value) -> Result<()> {
    db.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        (key, value.to_string()),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("t.db");
        set_setting(&open(&file).unwrap(), "theme", &"dark".into()).unwrap();
        let db = open(&file).unwrap();
        assert_eq!(get_setting(&db, "theme").unwrap(), Some("dark".into()));
        assert_eq!(get_setting(&db, "other").unwrap(), None);
    }

    #[test]
    fn refuses_newer_database() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("t.db");
        open(&file)
            .unwrap()
            .pragma_update(None, "user_version", 999)
            .unwrap();
        assert_eq!(open(&file).unwrap_err().code, "database_too_new");
    }
}
