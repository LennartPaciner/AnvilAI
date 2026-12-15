//! Startet, überwacht und beendet die Engine. Es läuft immer höchstens eine.

use super::{Adapter, Launch, job::Job};
use crate::error::{AppError, Result};
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

const LOG_LINES: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Idle,
    Loading,
    Ready,
    Failed,
}

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub phase: Phase,
    pub model_id: Option<i64>,
    /// Werte, mit denen die Engine wirklich gestartet wurde.
    pub params: Map<String, Value>,
    pub error: Option<AppError>,
}

struct Running {
    child: Child,
    _job: Job,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        // Warten, damit der Speicher frei ist, bevor das nächste Modell lädt.
        let _ = self.child.wait();
    }
}

#[derive(Clone)]
pub struct Endpoint {
    pub url: String,
    pub key: String,
}

struct Inner {
    running: Option<Running>,
    endpoint: Option<Endpoint>,
    status: Status,
    /// Zählt Starts, damit alte Überwachungen sich selbst beenden.
    generation: u64,
}

type Log = Arc<Mutex<VecDeque<String>>>;
type Listener = Box<dyn Fn(&Status) + Send + Sync>;

pub struct Manager {
    inner: Mutex<Inner>,
    log: Log,
    log_file: PathBuf,
    http: reqwest::Client,
    on_change: Listener,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Verwirft Systemproxy und Weiterleitungen: Anfragen bleiben auf diesem Gerät.
pub fn local_client() -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("HTTP client")
}

fn random_key() -> Result<String> {
    let mut bytes = [0u8; 24];
    getrandom::fill(&mut bytes).map_err(|e| AppError::new("engine_start", e))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn capture(stream: impl Read + Send + 'static, log: Log, file: Arc<Mutex<File>>) {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stream);
        let mut line = Vec::new();
        while matches!(reader.read_until(b'\n', &mut line), Ok(n) if n > 0) {
            let text = String::from_utf8_lossy(&line).trim_end().to_string();
            line.clear();
            let _ = writeln!(lock(&file), "{text}");
            let mut log = lock(&log);
            if log.len() == LOG_LINES {
                log.pop_front();
            }
            log.push_back(text);
        }
    });
}

impl Manager {
    pub fn new(log_file: PathBuf, on_change: Listener) -> Self {
        Self {
            inner: Mutex::new(Inner {
                running: None,
                endpoint: None,
                status: Status {
                    phase: Phase::Idle,
                    model_id: None,
                    params: Map::new(),
                    error: None,
                },
                generation: 0,
            }),
            log: Log::default(),
            log_file,
            http: local_client(),
            on_change,
        }
    }

    pub fn status(&self) -> Status {
        lock(&self.inner).status.clone()
    }

    pub fn log(&self) -> Vec<String> {
        lock(&self.log).iter().cloned().collect()
    }

    /// Adresse der Engine, aber nur wenn sie bereit ist.
    pub fn endpoint(&self) -> Result<Endpoint> {
        let inner = lock(&self.inner);
        match (&inner.endpoint, inner.status.phase) {
            (Some(e), Phase::Ready) => Ok(e.clone()),
            _ => Err(AppError::new("engine_not_ready", "")),
        }
    }

    fn set(&self, inner: &mut Inner, phase: Phase, error: Option<AppError>) {
        inner.status.phase = phase;
        inner.status.error = error;
        if phase == Phase::Idle {
            inner.status.model_id = None;
            inner.status.params.clear();
        }
        (self.on_change)(&inner.status);
    }

    pub fn stop(&self) {
        let mut inner = lock(&self.inner);
        inner.generation += 1;
        inner.running = None;
        inner.endpoint = None;
        self.set(&mut inner, Phase::Idle, None);
    }

    /// Startet die Engine und kehrt sofort zurück. Danach muss `watch` laufen.
    pub fn start(
        &self,
        adapter: &dyn Adapter,
        exe: &Path,
        model_id: i64,
        model: &Path,
        params: &Map<String, Value>,
    ) -> Result<u64> {
        let mut inner = lock(&self.inner);
        inner.generation += 1;
        inner.running = None;
        inner.endpoint = None;
        lock(&self.log).clear();
        inner.status.model_id = Some(model_id);
        inner.status.params = params.clone();

        match self.spawn(adapter, exe, model, params) {
            Ok((running, endpoint)) => {
                inner.running = Some(running);
                inner.endpoint = Some(endpoint);
                self.set(&mut inner, Phase::Loading, None);
                Ok(inner.generation)
            }
            Err(e) => {
                self.set(&mut inner, Phase::Failed, Some(e.clone()));
                Err(e)
            }
        }
    }

    fn spawn(
        &self,
        adapter: &dyn Adapter,
        exe: &Path,
        model: &Path,
        params: &Map<String, Value>,
    ) -> Result<(Running, Endpoint)> {
        let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
        let key = random_key()?;
        let mut command = adapter.command(&Launch {
            exe,
            model,
            params,
            port,
            key: &key,
        })?;
        // Pro Start eine frische Datei, so sammelt sich nichts an.
        let file = Arc::new(Mutex::new(File::create(&self.log_file)?));
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
            .map_err(|e| AppError::new("engine_start", format!("{}: {e}", exe.display())))?;
        let job = match Job::attach(&child) {
            Ok(job) => job,
            Err(e) => {
                let _ = child.kill();
                return Err(e);
            }
        };
        capture(child.stdout.take().unwrap(), self.log.clone(), file.clone());
        capture(child.stderr.take().unwrap(), self.log.clone(), file);
        Ok((
            Running { child, _job: job },
            Endpoint {
                url: format!("http://127.0.0.1:{port}"),
                key,
            },
        ))
    }

    /// Überwacht einen Start bis zu seinem Ende: erst Bereitschaft, dann Abstürze.
    /// Ohne Zeitlimit, weil große Modelle lange laden. Abbrechen geht über `stop`.
    pub async fn watch(&self, generation: u64, health_path: &str) {
        loop {
            tokio::time::sleep(Duration::from_millis(400)).await;
            let url = {
                let mut inner = lock(&self.inner);
                if inner.generation != generation {
                    return;
                }
                let exited = inner
                    .running
                    .as_mut()
                    .and_then(|r| r.child.try_wait().ok().flatten());
                if let Some(code) = exited {
                    inner.running = None;
                    inner.endpoint = None;
                    let error = AppError::new("engine_exited", code);
                    self.set(&mut inner, Phase::Failed, Some(error));
                    return;
                }
                match (&inner.endpoint, inner.status.phase) {
                    (Some(e), Phase::Loading) => format!("{}{health_path}", e.url),
                    _ => continue,
                }
            };
            let request = self.http.get(url).timeout(Duration::from_secs(5)).send();
            if matches!(request.await, Ok(r) if r.status().is_success()) {
                let mut inner = lock(&self.inner);
                if inner.generation == generation {
                    self.set(&mut inner, Phase::Ready, None);
                }
            }
        }
    }
}

/// Fragt die Version ab. Das führt das Programm aus, also erst nach Zustimmung aufrufen.
pub fn probe_version(exe: &Path) -> Result<String> {
    let err = |e: String| AppError::new("engine_invalid", e);
    let mut child = std::process::Command::new(exe)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()
        .map_err(|e| err(e.to_string()))?;
    let _job = Job::attach(&child)?;
    for _ in 0..150 {
        if child.try_wait()?.is_some() {
            let out = child.wait_with_output()?;
            let text = format!(
                "{}\n{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            return text
                .lines()
                .find_map(|l| l.trim().strip_prefix("version:"))
                .map(|v| v.trim().to_string())
                .ok_or_else(|| err(exe.display().to_string()));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = child.kill();
    Err(err("timeout".into()))
}
