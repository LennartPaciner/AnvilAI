//! Schnittstelle zur UI. Hier steht nur Verdrahtung, keine Fachlogik.

use crate::engine::{
    self, chat,
    manager::{self, Phase},
};
use crate::error::{AppError, Result};
use crate::models::{Kind, detect, registry, suggest};
use crate::{App, db, firewall, hardware};
use rusqlite::OptionalExtension;
use serde::Serialize;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::{State, ipc::Channel};
use tokio::sync::oneshot;

type S<'a> = State<'a, Arc<App>>;

#[derive(Serialize)]
pub struct AppInfo {
    version: &'static str,
    data_dir: PathBuf,
    adapters: Vec<engine::AdapterInfo>,
}

#[tauri::command]
pub fn app_info(app: S) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        data_dir: app.data_dir.clone(),
        adapters: engine::describe(),
    }
}

#[tauri::command(async)]
pub fn get_setting(app: S, key: String) -> Result<Option<Value>> {
    db::get_setting(&app.db(), &key)
}

#[tauri::command(async)]
pub fn set_setting(app: S, key: String, value: Value) -> Result<()> {
    db::set_setting(&app.db(), &key, &value)
}

// Modelle

#[tauri::command(async)]
pub fn list_models(app: S) -> Result<Vec<registry::Model>> {
    registry::list(&app.db())
}

#[tauri::command(async)]
pub fn list_folders(app: S) -> Result<Vec<registry::Folder>> {
    registry::folders(&app.db())
}

#[tauri::command(async)]
pub fn add_folder(app: S, path: PathBuf) -> Result<registry::ScanReport> {
    registry::add_folder(&app.db(), &path)?;
    scan_models(app)
}

#[tauri::command(async)]
pub fn scan_models(app: S) -> Result<registry::ScanReport> {
    let templates = detect::load_templates(&app.data_dir.join("templates.json"))?;
    registry::scan(&mut app.db(), &templates)
}

#[tauri::command(async)]
pub fn add_model_file(app: S, path: PathBuf) -> Result<i64> {
    let templates = detect::load_templates(&app.data_dir.join("templates.json"))?;
    registry::add_file(&app.db(), &path, &templates)
}

/// Läuft gerade ein Modell, dessen Eintrag entfernt wurde, wird es entladen.
fn after_removal(app: &App) -> Result<()> {
    if let Some(id) = app.engine.status().model_id {
        let gone = registry::get(&app.db(), id).is_err();
        if gone {
            app.engine.stop();
        }
    }
    Ok(())
}

#[tauri::command(async)]
pub fn remove_folder(app: S, id: i64) -> Result<()> {
    registry::remove_folder(&app.db(), id)?;
    after_removal(&app)
}

#[tauri::command(async)]
pub fn remove_model(app: S, id: i64) -> Result<()> {
    registry::remove(&app.db(), id)?;
    after_removal(&app)
}

#[tauri::command(async)]
pub fn set_model_kind(app: S, id: i64, kind: Option<Kind>) -> Result<()> {
    registry::set_kind(&app.db(), id, kind)
}

#[tauri::command(async)]
pub fn set_model_params(app: S, id: i64, params: Map<String, Value>) -> Result<()> {
    registry::set_params(&app.db(), id, &params)
}

// Hardware und Vorschläge

#[derive(Serialize)]
pub struct HardwareReport {
    profile: hardware::Profile,
    changed: bool,
}

/// Analysiert die Hardware und gleicht sie mit dem gespeicherten Profil ab.
#[tauri::command(async)]
pub fn check_hardware(app: S) -> Result<HardwareReport> {
    let profile = hardware::analyse()?;
    let db = app.db();
    let saved = db::get_setting(&db, "hardware")?
        .and_then(|v| serde_json::from_value::<hardware::Profile>(v).ok());
    let differs = saved.as_ref() != Some(&profile);
    if differs {
        db::set_setting(&db, "hardware", &serde_json::to_value(&profile)?)?;
    }
    Ok(HardwareReport {
        profile,
        changed: differs && saved.is_some(),
    })
}

fn saved_profile(app: &App) -> Result<hardware::Profile> {
    let saved = db::get_setting(&app.db(), "hardware")?;
    match saved.and_then(|v| serde_json::from_value(v).ok()) {
        Some(profile) => Ok(profile),
        None => hardware::analyse(),
    }
}

#[tauri::command(async)]
pub fn memory_status(app: S) -> Result<hardware::Memory> {
    hardware::memory(&saved_profile(&app)?)
}

fn suggestion(app: &App, model: &registry::Model) -> Result<suggest::Suggestion> {
    let mut memory = hardware::memory(&saved_profile(app)?)?;
    // Ein Modellwechsel entlädt zuerst. Was die Engine belegt, steht also zur Verfügung.
    if matches!(app.engine.status().phase, Phase::Loading | Phase::Ready)
        && let Some(before) = app.memory_before.lock().unwrap().as_ref()
    {
        memory = memory.without_engine(before);
    }
    let all = registry::list(&app.db())?;
    Ok(suggest::suggest(model, &all, &memory))
}

#[tauri::command(async)]
pub fn suggest_model(app: S, id: i64) -> Result<suggest::Suggestion> {
    let model = registry::get(&app.db(), id)?;
    suggestion(&app, &model)
}

// Engines

#[derive(Serialize)]
pub struct Engine {
    id: i64,
    adapter: String,
    path: String,
    version: String,
    active: bool,
}

#[tauri::command(async)]
pub fn list_engines(app: S) -> Result<Vec<Engine>> {
    let db = app.db();
    let mut stmt = db.prepare("SELECT id, adapter, path, version, active FROM engines")?;
    let rows = stmt.query_map([], |r| {
        Ok(Engine {
            id: r.get(0)?,
            adapter: r.get(1)?,
            path: r.get(2)?,
            version: r.get(3)?,
            active: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<std::result::Result<_, _>>()?)
}

#[tauri::command(async)]
pub fn activate_engine(app: S, id: i64) -> Result<()> {
    app.db().execute(
        "UPDATE engines SET active = (id = ?1)
         WHERE adapter = (SELECT adapter FROM engines WHERE id = ?1)",
        [id],
    )?;
    Ok(())
}

/// Startet das Programm kurz, um die Version zu lesen. Die UI fragt vorher nach.
#[tauri::command(async)]
pub fn add_engine(app: S, adapter: String, path: PathBuf) -> Result<()> {
    engine::by_id(&adapter)?;
    let version = manager::probe_version(&path)?;
    let id = app.db().query_row(
        "INSERT INTO engines (adapter, path, version) VALUES (?1, ?2, ?3)
         ON CONFLICT(path) DO UPDATE SET version = excluded.version RETURNING id",
        (&adapter, path.to_string_lossy(), version),
        |r| r.get(0),
    )?;
    activate_engine(app, id)
}

#[tauri::command(async)]
pub fn remove_engine(app: S, id: i64) -> Result<()> {
    app.db()
        .execute("DELETE FROM engines WHERE id = ?1", [id])?;
    Ok(())
}

/// Alle Programme, die gesperrt werden sollen: AnvilAI selbst und jede Engine.
/// WebView2 fehlt, weil andere Apps dieselbe Programmdatei benutzen.
fn firewall_programs(app: &App) -> Result<Vec<PathBuf>> {
    let mut programs = vec![std::env::current_exe()?];
    let db = app.db();
    let mut stmt = db.prepare("SELECT path FROM engines ORDER BY id")?;
    for path in stmt.query_map([], |r| r.get::<_, String>(0))? {
        programs.push(path?.into());
    }
    Ok(programs)
}

#[tauri::command(async)]
pub fn firewall_status(app: S) -> Result<firewall::Status> {
    firewall::status(&firewall_programs(&app)?)
}

#[tauri::command(async)]
pub fn set_firewall(app: S, enabled: bool) -> Result<firewall::Status> {
    firewall::set(&firewall_programs(&app)?, enabled)
}

#[tauri::command(async)]
pub fn engine_status(app: S) -> manager::Status {
    app.engine.status()
}

#[tauri::command(async)]
pub fn engine_log(app: S) -> Vec<String> {
    app.engine.log()
}

#[tauri::command(async)]
pub fn load_model(app: S, id: i64) -> Result<()> {
    let model = registry::get(&app.db(), id)?;
    if !Path::new(&model.path).is_file() {
        return Err(AppError::new("model_file_missing", &model.path));
    }
    let adapter = engine::adapter_for(model.kind, model.info.format)?;
    let exe: Option<String> = app
        .db()
        .query_row(
            "SELECT path FROM engines WHERE adapter = ?1 AND active",
            [adapter.id()],
            |r| r.get(0),
        )
        .optional()?;
    let exe = exe.ok_or_else(|| AppError::new("no_engine", adapter.id()))?;

    // Altes Modell zuerst entladen, sonst rechnet der Vorschlag mit belegtem Speicher.
    app.engine.stop();
    *app.memory_before.lock().unwrap() = Some(hardware::memory(&saved_profile(&app)?)?);
    let mut params = suggestion(&app, &model)?.params;
    params.extend(model.params);

    let path = Path::new(&model.path);
    let generation = app
        .engine
        .start(adapter, Path::new(&exe), id, path, &params)?;
    let app = app.inner().clone();
    tauri::async_runtime::spawn(async move {
        app.engine.watch(generation, adapter.health_path()).await;
    });
    Ok(())
}

#[tauri::command(async)]
pub fn unload_model(app: S) {
    app.engine.stop();
}

// Chat

#[tauri::command]
pub async fn send_chat(
    app: S<'_>,
    messages: Vec<chat::Message>,
    events: Channel<chat::Event>,
) -> Result<()> {
    let endpoint = app.engine.endpoint()?;
    let params = match app.engine.status().model_id {
        Some(id) => registry::get(&app.db(), id)?.params,
        None => Map::new(),
    };
    let (stop, stopped) = oneshot::channel();
    // Ein neuer Chat ersetzt den alten: dessen Sender fällt weg und beendet ihn.
    *app.chat_stop.lock().unwrap() = Some(stop);
    let answer = chat::stream(&app.http, &endpoint, &messages, &params, |event| {
        events
            .send(event)
            .map_err(|e| AppError::new("chat_failed", e))
    });
    // Beim Stopp wird die Verbindung getrennt, daran erkennt die Engine den Abbruch.
    tokio::select! {
        result = answer => result,
        _ = stopped => Ok(()),
    }
}

#[tauri::command]
pub fn stop_chat(app: S) {
    app.chat_stop.lock().unwrap().take();
}
