//! Erzeugt Bilder und Videos. Es läuft immer höchstens ein Auftrag, eine Warteschlange gibt
//! es noch nicht. Fertiges liegt als Datei im Datenordner, die Angaben dazu als JSON daneben.

use super::process::{self, Line, Log, OnLine, Running, lock};
use super::sd;
use crate::error::{AppError, Result};
use crate::models::Kind;
use serde::Serialize;
use serde_json::{Value, json};
use std::hash::{DefaultHasher, Hash, Hasher};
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

/// Letzter Auftrag einer Art. Bild und Video haben je einen eigenen, damit ein Auftrag der
/// einen Seite das Ergebnis der anderen nicht verdrängt. Überlebt keinen Neustart.
#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub phase: Phase,
    pub kind: Kind,
    pub model_id: Option<i64>,
    /// Prompt des laufenden oder letzten Auftrags.
    pub prompt: String,
    /// Vorgegebene Bilder dieses Auftrags.
    pub reference: Option<Value>,
    pub step: u32,
    /// 0, solange die Engine noch lädt.
    pub steps: u32,
    /// Beginn in Millisekunden seit 1970.
    pub started: u64,
    /// Zuletzt fertig geworden. Bleibt stehen, bis das nächste Ergebnis da ist.
    pub file: Option<String>,
    pub error: Option<AppError>,
}

impl Status {
    fn idle(kind: Kind) -> Self {
        Self {
            phase: Phase::Idle,
            kind,
            model_id: None,
            prompt: String::new(),
            reference: None,
            step: 0,
            steps: 0,
            started: 0,
            file: None,
            error: None,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Item {
    name: String,
    path: PathBuf,
    /// Prompt, Einstellungen und Dauer. Leer, wenn die JSON-Datei fehlt.
    info: Option<Value>,
}

impl Item {
    fn new(path: &Path) -> Self {
        Self {
            path: path.into(),
            name: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into(),
            info: std::fs::read_to_string(path.with_extension("json"))
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok()),
        }
    }

    /// Ein vom User gewähltes Video, auch von außerhalb des Datenordners.
    pub fn video(path: &Path) -> Result<Self> {
        if !path.is_file() {
            return Err(AppError::new("media_not_found", path.display()));
        }
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("avi"))
        {
            return Err(AppError::new("frame_unreadable", path.display()));
        }
        Ok(Self::new(path))
    }
}

/// Unterordner, Anfang des Dateinamens und Endung. Nach der Endung wählt die Engine das Format.
fn files(kind: Kind) -> Result<(&'static str, &'static str, &'static str)> {
    match kind {
        Kind::Image => Ok(("images", "image", "png")),
        Kind::Video => Ok(("videos", "video", "avi")),
        _ => Err(AppError::new("no_adapter", format!("{kind:?}"))),
    }
}

struct Inner {
    running: Option<Running>,
    image: Status,
    video: Status,
    /// Art des laufenden oder letzten Auftrags.
    kind: Kind,
    output: PathBuf,
    /// Zählt Aufträge, damit alte Überwachungen sich selbst beenden.
    generation: u64,
    last_error: String,
}

impl Inner {
    fn status(&mut self) -> &mut Status {
        match self.kind {
            Kind::Video => &mut self.video,
            _ => &mut self.image,
        }
    }
    fn is_running(&self) -> bool {
        [&self.image, &self.video]
            .iter()
            .any(|s| s.phase == Phase::Running)
    }
}

type Listener = Box<dyn Fn(&Status) + Send + Sync>;

pub struct Jobs {
    inner: Mutex<Inner>,
    log: Log,
    log_file: PathBuf,
    /// Datenordner, darunter hat jede Art ihren eigenen Ordner.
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
                image: Status::idle(Kind::Image),
                video: Status::idle(Kind::Video),
                kind: Kind::Image,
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

    /// Bild und Video, in dieser Reihenfolge.
    pub fn statuses(&self) -> [Status; 2] {
        let inner = lock(&self.inner);
        [inner.image.clone(), inner.video.clone()]
    }

    pub fn is_running(&self) -> bool {
        lock(&self.inner).is_running()
    }

    /// Ordner dieser Art. Legt ihn an, wenn es noch keinen gibt.
    pub fn folder(&self, kind: Kind) -> Result<PathBuf> {
        let dir = self.dir.join(files(kind)?.0);
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    /// `build` bekommt den Pfad der Ausgabedatei. `info` wird nach Erfolg daneben gespeichert.
    pub fn start(
        self: &Arc<Self>,
        exe: &Path,
        kind: Kind,
        model_id: i64,
        mut info: Value,
        build: impl FnOnce(&Path) -> Result<Command>,
    ) -> Result<()> {
        let mut inner = lock(&self.inner);
        if inner.is_running() {
            return Err(AppError::new("media_running", ""));
        }
        let (_, prefix, extension) = files(kind)?;
        let dir = self.folder(kind)?;
        let started = now();
        let output = dir.join(format!("{prefix}-{started}.{extension}"));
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
        inner.kind = kind;
        let status = inner.status();
        *status = Status {
            phase: Phase::Running,
            model_id: Some(model_id),
            prompt: info["prompt"].as_str().unwrap_or_default().to_string(),
            reference: info.get("reference").filter(|r| !r.is_null()).cloned(),
            started,
            file: status.file.take(),
            ..Status::idle(kind)
        };
        (self.on_change)(status);
        drop(inner);

        info["created"] = json!(started);
        let jobs = self.clone();
        std::thread::spawn(move || jobs.watch(generation, info));
        Ok(())
    }

    fn read_line(&self, generation: u64, kind: Line, text: &str) {
        let mut inner = lock(&self.inner);
        if inner.generation != generation || !inner.is_running() {
            return;
        }
        if kind == Line::Err && !text.trim().is_empty() {
            inner.last_error = text.trim().to_string();
        }
        if let Some((step, steps)) = sd::progress(text)
            && (step, steps) != (inner.status().step, inner.status().steps)
        {
            let status = inner.status();
            (status.step, status.steps) = (step, steps);
            (self.on_change)(status);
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
            info["duration"] = json!(now().saturating_sub(inner.status().started) / 1000);
            // Das Ergebnis ist fertig. Fehlende Angaben dazu machen es nicht ungültig.
            let _ = std::fs::write(output.with_extension("json"), info.to_string());
            inner.status().phase = Phase::Done;
            inner.status().file = output.file_name().map(|n| n.to_string_lossy().into_owned());
        } else {
            let _ = std::fs::remove_file(&output);
            let detail = match inner.last_error.as_str() {
                "" => code.to_string(),
                text => format!("{text} ({code})"),
            };
            inner.status().phase = Phase::Failed;
            inner.status().error = Some(AppError::new("media_failed", detail));
        }
        (self.on_change)(inner.status());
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
        inner.status().phase = Phase::Stopped;
        (self.on_change)(inner.status());
    }

    /// Neueste zuerst, ohne die Datei, die gerade entsteht.
    pub fn list(&self, kind: Kind) -> Result<Vec<Item>> {
        let (folder, _, extension) = files(kind)?;
        let dir = self.dir.join(folder);
        if !dir.is_dir() {
            return Ok(vec![]);
        }
        let unfinished = {
            let inner = lock(&self.inner);
            inner.is_running().then(|| inner.output.clone())
        };
        let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension().is_some_and(|e| e == extension) && Some(p) != unfinished.as_ref()
            })
            .collect();
        files.sort();
        files.reverse();
        Ok(files.iter().map(|path| Item::new(path)).collect())
    }

    /// Speichert ein Einzelbild (JPEG) eines fertigen Videos, damit es das nächste beginnen kann.
    /// Je Video eine Datei, ein zweiter Aufruf ersetzt sie.
    pub fn save_frame(&self, video: &Path, jpeg: &[u8]) -> Result<PathBuf> {
        Item::video(video)?;
        if !jpeg.starts_with(&[0xff, 0xd8]) {
            return Err(AppError::new("frame_unreadable", video.display()));
        }
        let dir = self.dir.join("frames");
        std::fs::create_dir_all(&dir)?;
        let mut name = video.file_stem().unwrap_or_default().to_os_string();
        if video.parent() != Some(&self.folder(Kind::Video)?) {
            // Dateien aus anderen Ordnern können gleich heißen.
            let mut hash = DefaultHasher::new();
            video.hash(&mut hash);
            name.push(format!("-{:016x}", hash.finish()));
        }
        name.push(".jpg");
        let file = dir.join(name);
        std::fs::write(&file, jpeg)?;
        Ok(file)
    }

    /// Nimmt nur Namen aus dem eigenen Ordner an, keine Pfade.
    pub fn path(&self, kind: Kind, name: &str) -> Result<PathBuf> {
        self.list(kind)?
            .into_iter()
            .find(|item| item.name == name)
            .map(|item| item.path)
            .ok_or_else(|| AppError::new("media_not_found", name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn jobs(dir: &Path) -> Arc<Jobs> {
        Arc::new(Jobs::new(
            dir.into(),
            dir.join("media.log"),
            Log::default(),
            Box::new(|_| {}),
        ))
    }

    /// Spielt eine Engine nach: PowerShell führt `script` aus, `$out` ist die Ausgabedatei.
    fn run(jobs: &Arc<Jobs>, script: &str) -> Result<()> {
        run_as(jobs, Kind::Video, script)
    }

    fn run_as(jobs: &Arc<Jobs>, kind: Kind, script: &str) -> Result<()> {
        let info = json!({ "prompt": "Test" });
        jobs.start(Path::new("powershell"), kind, 1, info, |out| {
            let mut cmd = Command::new("powershell");
            let script = format!("$out = '{}'; {script}", out.display());
            cmd.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
            Ok(cmd)
        })
    }

    /// Wartet auf das Ende und liefert den Stand dieser Art.
    fn finished(jobs: &Jobs, kind: Kind) -> Status {
        let start = Instant::now();
        loop {
            if !jobs.is_running() {
                let [image, video] = jobs.statuses();
                return if kind == Kind::Image { image } else { video };
            }
            assert!(start.elapsed().as_secs() < 30);
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn finished_video_is_listed() {
        let dir = tempfile::tempdir().unwrap();
        let jobs = jobs(dir.path());
        let script = r#"[Console]::Write("`r|=> | 2/4 - 1.00s/it"); Set-Content $out x"#;
        run(&jobs, script).unwrap();
        let status = finished(&jobs, Kind::Video);
        assert_eq!(status.phase, Phase::Done, "{status:?}");
        assert_eq!((status.step, status.steps), (2, 4));
        assert_eq!(status.prompt, "Test");
        let list = jobs.list(Kind::Video).unwrap();
        assert_eq!(Some(&list[0].name), status.file.as_ref());
        assert_eq!(list[0].info.as_ref().unwrap()["prompt"], "Test");
        assert!(jobs.path(Kind::Video, &list[0].name).is_ok());
        let outside = jobs.path(Kind::Video, "../media.log").unwrap_err();
        assert_eq!(outside.code, "media_not_found");
    }

    #[test]
    fn frame_of_a_video_is_saved() {
        let dir = tempfile::tempdir().unwrap();
        let jobs = jobs(dir.path());
        run(&jobs, "Set-Content $out x").unwrap();
        let name = finished(&jobs, Kind::Video).file.unwrap();
        let jpeg = [0xff, 0xd8, 1, 2];
        let video = jobs.path(Kind::Video, &name).unwrap();
        let path = jobs.save_frame(&video, &jpeg).unwrap();
        assert!(path.starts_with(dir.path().join("frames")));
        assert_eq!(path.extension().unwrap(), "jpg");
        assert_eq!(std::fs::read(&path).unwrap(), jpeg);
        assert_eq!(jobs.save_frame(&video, &jpeg).unwrap(), path);
        // Das Einzelbild taucht in keiner Liste auf.
        assert_eq!(jobs.list(Kind::Video).unwrap().len(), 1);
        assert!(jobs.list(Kind::Image).unwrap().is_empty());
        let code = |video: &Path, data: &[u8]| jobs.save_frame(video, data).unwrap_err().code;
        assert_eq!(code(&video, b"text"), "frame_unreadable");
        assert_eq!(code(&dir.path().join("weg.avi"), &jpeg), "media_not_found");
        assert_eq!(
            code(&dir.path().join("media.log"), &jpeg),
            "frame_unreadable"
        );

        // Videos aus anderen Ordnern gehen auch, gleiche Namen kommen sich nicht in die Quere.
        let other = dir.path().join(&name);
        std::fs::write(&other, "x").unwrap();
        std::fs::write(other.with_extension("json"), r#"{"prompt":"Alt"}"#).unwrap();
        assert_eq!(Item::video(&other).unwrap().info.unwrap()["prompt"], "Alt");
        assert_ne!(jobs.save_frame(&other, &jpeg).unwrap(), path);
    }

    #[test]
    fn images_and_videos_stay_apart() {
        let dir = tempfile::tempdir().unwrap();
        let jobs = jobs(dir.path());
        run_as(&jobs, Kind::Image, "Set-Content $out x").unwrap();
        let status = finished(&jobs, Kind::Image);
        assert_eq!((status.phase, status.kind), (Phase::Done, Kind::Image));
        let images = jobs.list(Kind::Image).unwrap();
        assert!(
            images[0]
                .path
                .ends_with(format!("images/{}", images[0].name))
        );
        assert!(images[0].name.ends_with(".png"));
        assert!(jobs.list(Kind::Video).unwrap().is_empty());
        assert!(jobs.path(Kind::Video, &images[0].name).is_err());
        assert_eq!(
            run_as(&jobs, Kind::Text, "exit").unwrap_err().code,
            "no_adapter"
        );
    }

    #[test]
    fn failure_shows_the_reason() {
        let dir = tempfile::tempdir().unwrap();
        let jobs = jobs(dir.path());
        let script = "Set-Content $out x; [Console]::Error.WriteLine('kein Speicher'); exit 3";
        run(&jobs, script).unwrap();
        let status = finished(&jobs, Kind::Video);
        assert_eq!(status.phase, Phase::Failed);
        assert!(status.error.unwrap().detail.contains("kein Speicher"));
        assert!(jobs.list(Kind::Video).unwrap().is_empty());
    }

    #[test]
    fn stop_ends_the_engine_and_allows_a_new_job() {
        let dir = tempfile::tempdir().unwrap();
        let jobs = jobs(dir.path());
        run(&jobs, "Start-Sleep 60").unwrap();
        assert_eq!(run(&jobs, "exit").unwrap_err().code, "media_running");
        let start = Instant::now();
        jobs.stop();
        assert!(start.elapsed().as_secs() < 5);
        assert_eq!(jobs.statuses()[1].phase, Phase::Stopped);
        run(&jobs, "Set-Content $out x").unwrap();
        assert_eq!(finished(&jobs, Kind::Video).phase, Phase::Done);
    }

    #[test]
    fn last_result_survives_other_jobs() {
        let dir = tempfile::tempdir().unwrap();
        let jobs = jobs(dir.path());
        run_as(&jobs, Kind::Image, "Set-Content $out x").unwrap();
        let file = finished(&jobs, Kind::Image).file.unwrap();
        // Ein Auftrag der anderen Seite ändert hier nichts.
        run(&jobs, "exit 3").unwrap();
        assert_eq!(finished(&jobs, Kind::Video).phase, Phase::Failed);
        let image = &jobs.statuses()[0];
        assert_eq!(
            (image.phase, image.file.as_ref()),
            (Phase::Done, Some(&file))
        );
        // Auch ein neuer auf derselben Seite lässt das alte Ergebnis stehen, bis er fertig ist.
        run_as(&jobs, Kind::Image, "exit 3").unwrap();
        assert_eq!(jobs.statuses()[0].file.as_ref(), Some(&file));
        let image = finished(&jobs, Kind::Image);
        assert_eq!((image.phase, image.file), (Phase::Failed, Some(file)));
        assert_eq!(jobs.statuses()[1].phase, Phase::Failed);
    }
}
