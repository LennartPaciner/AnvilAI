mod commands;
mod db;
mod engine;
mod error;
mod firewall;
mod hardware;
mod models;
mod offline;

use engine::manager::{Manager, local_client};
use engine::{media::Jobs, process::Log};
use error::{AppError, Result};
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::{Emitter, Manager as _};
use tokio::sync::oneshot;

pub struct App {
    data_dir: PathBuf,
    db: Mutex<Connection>,
    engine: Manager,
    media: Arc<Jobs>,
    /// Freier Speicher direkt vor dem letzten Start der Engine.
    memory_before: Mutex<Option<hardware::Memory>>,
    http: reqwest::Client,
    chat_stop: Mutex<Option<oneshot::Sender<()>>>,
}

impl App {
    fn db(&self) -> MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// `ANVILAI_DATA_DIR` erlaubt einen getrennten Datenordner, z. B. zum Testen.
fn data_dir() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("ANVILAI_DATA_DIR") {
        return Ok(dir.into());
    }
    std::env::var_os("LOCALAPPDATA")
        .map(|d| PathBuf::from(d).join("AnvilAI"))
        .ok_or_else(|| AppError::new("io", "LOCALAPPDATA"))
}

fn setup(handle: tauri::AppHandle) -> Result<App> {
    let data_dir = data_dir()?;
    let logs = data_dir.join("logs");
    std::fs::create_dir_all(&logs)?;
    let db = db::open(&data_dir.join("anvilai.db"))?;
    // Beide Engines laufen nie gleichzeitig und teilen sich das sichtbare Protokoll.
    let log = Log::default();
    let media_handle = handle.clone();
    Ok(App {
        db: Mutex::new(db),
        media: Arc::new(Jobs::new(
            data_dir.clone(),
            logs.join("media.log"),
            log.clone(),
            Box::new(move |status| {
                let _ = media_handle.emit("media-status", status);
            }),
        )),
        engine: Manager::new(
            logs.join("engine.log"),
            log,
            Box::new(move |status| {
                let _ = handle.emit("engine-status", status);
            }),
        ),
        memory_before: Mutex::new(None),
        http: local_client(),
        chat_stop: Mutex::new(None),
        data_dir,
    })
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(offline::guard())
        .setup(|app| {
            let state = setup(app.handle().clone())?;
            app.manage(Arc::new(state));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::get_setting,
            commands::set_setting,
            commands::list_models,
            commands::list_folders,
            commands::add_folder,
            commands::scan_models,
            commands::add_model_file,
            commands::remove_folder,
            commands::remove_model,
            commands::set_model_kind,
            commands::set_model_params,
            commands::check_hardware,
            commands::memory_status,
            commands::suggest_model,
            commands::list_engines,
            commands::activate_engine,
            commands::add_engine,
            commands::remove_engine,
            commands::firewall_status,
            commands::set_firewall,
            commands::engine_status,
            commands::engine_log,
            commands::load_model,
            commands::unload_model,
            commands::send_chat,
            commands::stop_chat,
            commands::create_media,
            commands::stop_media,
            commands::media_status,
            commands::list_media,
            commands::read_media,
            commands::show_media,
            commands::save_frame,
            commands::video_item,
            commands::read_video,
            commands::media_folder,
            commands::read_image,
            commands::open_media_folder,
            commands::set_fullscreen,
            commands::missing_files,
        ])
        .build(tauri::generate_context!())
        .expect("AnvilAI konnte nicht starten")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                let app = app.state::<Arc<App>>();
                app.engine.stop();
                app.media.stop();
            }
        });
}
