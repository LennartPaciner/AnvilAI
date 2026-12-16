//! Schnittstelle zur UI. Hier steht nur Verdrahtung, keine Fachlogik.

use crate::engine::{
    self, chat,
    manager::{self, Phase},
    video,
};
use crate::error::{AppError, Result};
use crate::models::{Kind, detect, registry, suggest};
use crate::{App, db, firewall, hardware};
use rusqlite::OptionalExtension;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::os::windows::process::CommandExt;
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
    let version = manager::probe_version(engine::by_id(&adapter)?, &path)?;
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

/// Liefert das Modell, sofern seine Datei noch da ist.
fn existing_model(app: &App, id: i64) -> Result<registry::Model> {
    let model = registry::get(&app.db(), id)?;
    if !Path::new(&model.path).is_file() {
        return Err(AppError::new("model_file_missing", &model.path));
    }
    Ok(model)
}

fn active_engine(app: &App, adapter: &dyn engine::Adapter) -> Result<PathBuf> {
    let exe: Option<String> = app
        .db()
        .query_row(
            "SELECT path FROM engines WHERE adapter = ?1 AND active",
            [adapter.id()],
            |r| r.get(0),
        )
        .optional()?;
    exe.map(PathBuf::from)
        .ok_or_else(|| AppError::new("no_engine", adapter.id()))
}

#[tauri::command(async)]
pub fn load_model(app: S, id: i64) -> Result<()> {
    if app.video.is_running() {
        return Err(AppError::new("video_running", ""));
    }
    let model = existing_model(&app, id)?;
    let adapter = engine::adapter_for(model.kind, model.info.format)?;
    let server = adapter
        .server()
        .ok_or_else(|| AppError::new("no_adapter", adapter.id()))?;
    let exe = active_engine(&app, adapter)?;

    // Altes Modell zuerst entladen, sonst rechnet der Vorschlag mit belegtem Speicher.
    app.engine.stop();
    *app.memory_before.lock().unwrap() = Some(hardware::memory(&saved_profile(&app)?)?);
    let mut params = suggestion(&app, &model)?.params;
    params.extend(model.params);

    let path = Path::new(&model.path);
    let generation = app.engine.start(server, &exe, id, path, &params)?;
    let app = app.inner().clone();
    tauri::async_runtime::spawn(async move {
        app.engine.watch(generation, server.health_path()).await;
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

// Video

/// Teile, ohne die ein Video trotzdem entsteht, nur eben ohne Ton.
const OPTIONAL_PARTS: &[&str] = &["audio_vae"];

/// Wahl des Users (`part.<rolle>`), sonst das einzige passende Teil. Bei mehreren
/// passenden rät die App nicht.
fn chosen_parts(
    app: &App,
    parts: &[suggest::Part],
    params: &Map<String, Value>,
) -> Result<Vec<(String, PathBuf)>> {
    let mut out = Vec::new();
    for part in parts {
        let own = params
            .get(&format!("part.{}", part.role))
            .and_then(Value::as_i64);
        let id = own.or(match part.candidates.as_slice() {
            [only] => Some(only.id),
            _ => None,
        });
        match id {
            Some(id) => out.push((part.role.clone(), existing_model(app, id)?.path.into())),
            None if OPTIONAL_PARTS.contains(&part.role.as_str()) => {}
            None => return Err(AppError::new("part_missing", &part.role)),
        }
    }
    Ok(out)
}

#[tauri::command(async)]
pub fn create_video(app: S, id: i64, prompt: String, image: Option<PathBuf>) -> Result<()> {
    if app.video.is_running() {
        return Err(AppError::new("video_running", ""));
    }
    let model = existing_model(&app, id)?;
    let adapter = engine::adapter_for(model.kind, model.info.format)?;
    let exe = active_engine(&app, adapter)?;
    let suggestion = suggestion(&app, &model)?;
    let parts = chosen_parts(&app, &suggestion.parts, &model.params)?;
    let loras = engine::sd::chosen_loras(&model.params)
        .into_iter()
        .map(|(id, strength)| Ok((existing_model(&app, id)?.path.into(), strength)))
        .collect::<Result<Vec<(PathBuf, f64)>>>()?;
    if let Some(missing) = image.as_ref().filter(|p| !p.is_file()) {
        return Err(AppError::new("image_missing", missing.display()));
    }
    let mut params = suggestion.params;
    params.extend(model.params.clone());
    params.retain(|key, _| !key.starts_with("part.") && !key.starts_with("lora."));
    let seed = match params.get("seed").and_then(Value::as_u64) {
        Some(seed) => seed,
        None => getrandom::u32()
            .map_err(|e| AppError::new("engine_start", e))?
            .into(),
    };
    // Den wirklich benutzten Seed festhalten, damit sich das Video wiederholen lässt.
    params.insert("seed".into(), seed.into());
    // Alles, was „Einstellungen übernehmen“ später braucht. Pfade, weil Nummern sich ändern können.
    let info = serde_json::json!({
        "prompt": prompt,
        "model": model.name,
        "model_path": model.path,
        "params": params,
        "parts": parts.iter().cloned().collect::<BTreeMap<_, _>>(),
        "loras": loras
            .iter()
            .map(|(path, strength)| serde_json::json!({ "path": path, "strength": strength }))
            .collect::<Vec<_>>(),
        "image": image,
    });

    // Ein geladenes Textmodell würde den Speicher blockieren.
    app.engine.stop();
    let max_ram = hardware::memory(&saved_profile(&app)?)?.ram_budget();
    app.video.start(&exe, id, info, |output| {
        engine::sd::video_command(&engine::sd::Request {
            exe: &exe,
            model: Path::new(&model.path),
            complete: model.detection.label.is_some() && model.detection.needs.is_empty(),
            parts: &parts,
            loras: &loras,
            image: image.as_deref(),
            prompt: &prompt,
            params: &params,
            seed,
            max_ram,
            output,
        })
    })
}

#[tauri::command(async)]
pub fn stop_video(app: S) {
    app.video.stop();
}

#[tauri::command(async)]
pub fn video_status(app: S) -> video::Status {
    app.video.status()
}

#[tauri::command(async)]
pub fn list_videos(app: S) -> Result<Vec<video::Video>> {
    app.video.list()
}

/// Liefert die Datei als Rohdaten. So braucht die Oberfläche keinen Dateizugriff.
#[tauri::command(async)]
pub fn read_video(app: S, name: String) -> Result<tauri::ipc::Response> {
    let data = std::fs::read(app.video.path(&name)?)?;
    Ok(tauri::ipc::Response::new(data))
}

/// Welche dieser Dateien es nicht mehr gibt.
#[tauri::command(async)]
pub fn missing_files(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    paths.into_iter().filter(|p| !p.is_file()).collect()
}

/// Zeigt die Datei im Windows-Explorer.
#[tauri::command(async)]
pub fn show_video(app: S, name: String) -> Result<()> {
    let path = app.video.path(&name)?;
    // Der Explorer versteht die Option nur, wenn allein der Pfad in Anführungszeichen steht.
    std::process::Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn()?;
    Ok(())
}
