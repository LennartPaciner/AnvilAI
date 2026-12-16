//! Erzeugt Videos. Es läuft immer höchstens ein Auftrag, eine Warteschlange gibt es noch
//! nicht. Fertige Videos liegen als Datei im Datenordner, die Angaben dazu als JSON daneben.

use super::process::{self, Line, Log, OnLine, Running, lock};
use super::sd;
use crate::error::{AppError, Result};
use serde::Serialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Idle,
    Running,
    Done,
    Stopped,
    Failed,
}

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub phase: Phase,
    pub model_id: Option<i64>,
    /// Prompt des laufenden oder letzten Auftrags.
    pub prompt: String,
    pub step: u32,
    /// 0, solange die Engine noch lädt.
    pub steps: u32,
    /// Beginn in Millisekunden seit 1970.
    pub started: u64,
    pub file: Option<String>,
    pub error: Option<AppError>,
}

#[derive(Debug, Serialize)]
pub struct Video {
    name: String,
    /// Prompt, Einstellungen und Dauer. Leer, wenn die JSON-Datei fehlt.
    info: Option<Value>,
}

struct Inner {
    running: Option<Running>,
    status: Status,
    output: PathBuf,
    /// Zählt Aufträge, damit alte Überwachungen sich selbst beenden.
    generation: u64,
    last_error: String,
}

type Listener = Box<dyn Fn(&Status) + Send + Sync>;

pub struct Jobs {
    inner: Mutex<Inner>,
    log: Log,
    log_file: PathBuf,
    dir: PathBuf,
    on_change: Listener,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

impl Jobs {
    pub fn new(dir: PathBuf, log_file: PathBuf, log: Log, on_change: Listener) -> Self {
        Self {
            inner: Mutex::new(Inner {
                running: None,
                status: Status {
                    phase: Phase::Idle,
                    model_id: None,
                    prompt: String::new(),
                    step: 0,
                    steps: 0,
                    started: 0,
                    file: None,
                    error: None,
                },
                output: PathBuf::new(),
                generation: 0,
                last_error: String::new(),
            }),
            log,
            log_file,
            dir,
            on_change,
        }
    }

    pub fn status(&self) -> Status {
        lock(&self.inner).status.clone()
    }

    pub fn is_running(&self) -> bool {
        self.status().phase == Phase::Running
    }

    /// `build` bekommt den Pfad der Ausgabedatei. `info` wird nach Erfolg daneben gespeichert.
    pub fn start(
        self: &Arc<Self>,
        exe: &Path,
        model_id: i64,
        mut info: Value,
        build: impl FnOnce(&Path) -> Result<Command>,
    ) -> Result<()> {
        let mut inner = lock(&self.inner);
        if inner.status.phase == Phase::Running {
            return Err(AppError::new("video_running", ""));
        }
        std::fs::create_dir_all(&self.dir)?;
        let started = now();
        let output = self.dir.join(format!("video-{started}.avi"));
        let command = build(&output)?;

        inner.generation += 1;
        let generation = inner.generation;
        let jobs = Arc::downgrade(self);
        let on_line: OnLine = Arc::new(move |kind, text| {
            if let Some(jobs) = jobs.upgrade() {
                jobs.read_line(generation, kind, text);
            }
        });
        inner.last_error.clear();
        inner.running = Some(process::spawn(
            command,
            exe,
            &self.log,
            &self.log_file,
            on_line,
        )?);
        inner.output = output;
        inner.status = Status {
            phase: Phase::Running,
            model_id: Some(model_id),
            prompt: info["prompt"].as_str().unwrap_or_default().to_string(),
            step: 0,
            steps: 0,
            started,
            file: None,
            error: None,
        };
        (self.on_change)(&inner.status);
        drop(inner);

        info["created"] = json!(started);
        let jobs = self.clone();
        std::thread::spawn(move || jobs.watch(generation, info));
        Ok(())
    }

    fn read_line(&self, generation: u64, kind: Line, text: &str) {
        let mut inner = lock(&self.inner);
        if inner.generation != generation || inner.status.phase != Phase::Running {
            return;
        }
        if kind == Line::Err && !text.trim().is_empty() {
            inner.last_error = text.trim().to_string();
        }
        if let Some((step, steps)) = sd::progress(text)
            && (step, steps) != (inner.status.step, inner.status.steps)
        {
            (inner.status.step, inner.status.steps) = (step, steps);
            (self.on_change)(&inner.status);
        }
    }

    fn watch(&self, generation: u64, mut info: Value) {
        let (code, readers) = loop {
            std::thread::sleep(Duration::from_millis(300));
            let mut inner = lock(&self.inner);
            if inner.generation != generation {
                return;
            }
            let Some(running) = inner.running.as_mut() else {
                return;
            };
            if let Ok(Some(code)) = running.child.try_wait() {
                break (code, std::mem::take(&mut running.readers));
            }
        };
        // Ohne Sperre warten: Die Leser brauchen sie für die letzten Zeilen.
        for reader in readers {
            let _ = reader.join();
        }

        let mut inner = lock(&self.inner);
        if inner.generation != generation {
            return;
        }
        inner.running = None;
        let output = inner.output.clone();
        if code.success() && output.is_file() {
            info["duration"] = json!(now().saturating_sub(inner.status.started) / 1000);
            // Das Video ist fertig. Fehlende Angaben dazu machen es nicht ungültig.
            let _ = std::fs::write(output.with_extension("json"), info.to_string());
            inner.status.phase = Phase::Done;
            inner.status.file = output.file_name().map(|n| n.to_string_lossy().into_owned());
        } else {
            let _ = std::fs::remove_file(&output);
            let detail = match inner.last_error.as_str() {
                "" => code.to_string(),
                text => format!("{text} ({code})"),
            };
            inner.status.phase = Phase::Failed;
            inner.status.error = Some(AppError::new("video_failed", detail));
        }
        (self.on_change)(&inner.status);
    }

    pub fn stop(&self) {
        let mut inner = lock(&self.inner);
        let Some(running) = inner.running.take() else {
            return;
        };
        inner.generation += 1;
        // Beendet die Engine und wartet auf ihr Ende, erst dann lässt sich die Datei löschen.
        drop(running);
        let _ = std::fs::remove_file(&inner.output);
        inner.status.phase = Phase::Stopped;
        (self.on_change)(&inner.status);
    }

    /// Neueste zuerst, ohne das Video, das gerade entsteht.
    pub fn list(&self) -> Result<Vec<Video>> {
        if !self.dir.is_dir() {
            return Ok(vec![]);
        }
        let unfinished = {
            let inner = lock(&self.inner);
            (inner.status.phase == Phase::Running).then(|| inner.output.clone())
        };
        let mut files: Vec<PathBuf> = std::fs::read_dir(&self.dir)?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "avi") && Some(p) != unfinished.as_ref())
            .collect();
        files.sort();
        files.reverse();
        Ok(files
            .iter()
            .map(|path| Video {
                name: path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into(),
                info: std::fs::read_to_string(path.with_extension("json"))
                    .ok()
                    .and_then(|t| serde_json::from_str(&t).ok()),
            })
            .collect())
    }

    /// Nimmt nur Namen von Videos aus dem eigenen Ordner an, keine Pfade.
    pub fn path(&self, name: &str) -> Result<PathBuf> {
        if self.list()?.iter().any(|v| v.name == name) {
            Ok(self.dir.join(name))
        } else {
            Err(AppError::new("video_not_found", name))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn jobs(dir: &Path) -> Arc<Jobs> {
        Arc::new(Jobs::new(
            dir.join("videos"),
            dir.join("video.log"),
            Log::default(),
            Box::new(|_| {}),
        ))
    }

    /// Spielt eine Engine nach: PowerShell führt `script` aus, `$out` ist die Ausgabedatei.
    fn run(jobs: &Arc<Jobs>, script: &str) -> Result<()> {
        let info = json!({ "prompt": "Test" });
        jobs.start(Path::new("powershell"), 1, info, |out| {
            let mut cmd = Command::new("powershell");
            let script = format!("$out = '{}'; {script}", out.display());
            cmd.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
            Ok(cmd)
        })
    }

    fn finished(jobs: &Jobs) -> Status {
        let start = Instant::now();
        loop {
            let status = jobs.status();
            if status.phase != Phase::Running {
                return status;
            }
            assert!(start.elapsed().as_secs() < 30, "{status:?}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn finished_video_is_listed() {
        let dir = tempfile::tempdir().unwrap();
        let jobs = jobs(dir.path());
        let script = r#"[Console]::Write("`r|=> | 2/4 - 1.00s/it"); Set-Content $out x"#;
        run(&jobs, script).unwrap();
        let status = finished(&jobs);
        assert_eq!(status.phase, Phase::Done, "{status:?}");
        assert_eq!((status.step, status.steps), (2, 4));
        assert_eq!(status.prompt, "Test");
        let list = jobs.list().unwrap();
        assert_eq!(Some(&list[0].name), status.file.as_ref());
        assert_eq!(list[0].info.as_ref().unwrap()["prompt"], "Test");
        assert!(jobs.path(&list[0].name).is_ok());
        let outside = jobs.path("../video.log").unwrap_err();
        assert_eq!(outside.code, "video_not_found");
    }

    #[test]
    fn failure_shows_the_reason() {
        let dir = tempfile::tempdir().unwrap();
        let jobs = jobs(dir.path());
        let script = "Set-Content $out x; [Console]::Error.WriteLine('kein Speicher'); exit 3";
        run(&jobs, script).unwrap();
        let status = finished(&jobs);
        assert_eq!(status.phase, Phase::Failed);
        assert!(status.error.unwrap().detail.contains("kein Speicher"));
        assert!(jobs.list().unwrap().is_empty());
    }

    #[test]
    fn stop_ends_the_engine_and_allows_a_new_job() {
        let dir = tempfile::tempdir().unwrap();
        let jobs = jobs(dir.path());
        run(&jobs, "Start-Sleep 60").unwrap();
        assert_eq!(run(&jobs, "exit").unwrap_err().code, "video_running");
        let start = Instant::now();
        jobs.stop();
        assert!(start.elapsed().as_secs() < 5);
        assert_eq!(jobs.status().phase, Phase::Stopped);
        run(&jobs, "Set-Content $out x").unwrap();
        assert_eq!(finished(&jobs).phase, Phase::Done);
    }
}
