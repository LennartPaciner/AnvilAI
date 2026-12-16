//! Startet eine Engine als überwachten Prozess und liest ihre Ausgabe mit.

use super::job::{self, Job};
use crate::error::{AppError, Result};
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

const LOG_LINES: usize = 300;

pub type Log = Arc<Mutex<VecDeque<String>>>;

pub fn lock<T: ?Sized>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Line {
    Out,
    Err,
    /// Wird von der Engine gleich wieder überschrieben, z. B. ein Fortschrittsbalken.
    Progress,
}

pub type OnLine = Arc<dyn Fn(Line, &str) + Send + Sync>;

pub struct Running {
    pub child: Child,
    _job: Job,
    /// Enden, sobald die Engine ihre Ausgabe schließt.
    pub readers: Vec<JoinHandle<()>>,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        // Warten, damit der Speicher frei ist, bevor das nächste Modell lädt.
        let _ = self.child.wait();
    }
}

/// Entfernt Steuerzeichen für die Konsole, z. B. Farben.
fn clean(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
        } else if chars.next() == Some('[') {
            chars.by_ref().find(|c| c.is_ascii_alphabetic());
        }
    }
    out.trim_end().to_string()
}

fn capture(
    stream: impl Read + Send + 'static,
    kind: Line,
    log: Log,
    file: Arc<Mutex<File>>,
    on_line: OnLine,
) -> JoinHandle<()> {
    std::thread::spawn(move || {
        let finish = |line: &mut Vec<u8>, kind: Line| {
            let text = clean(line);
            line.clear();
            if kind != Line::Progress {
                let _ = writeln!(lock(&file), "{text}");
                let mut log = lock(&log);
                if log.len() == LOG_LINES {
                    log.pop_front();
                }
                log.push_back(text.clone());
            }
            on_line(kind, &text);
        };
        let mut reader = BufReader::new(stream);
        let mut chunk = [0u8; 4096];
        let mut line = Vec::new();
        // `\r` allein heißt: Zeile wird überschrieben. `\r\n` ist ein normales Zeilenende.
        let mut returned = false;
        while let Ok(n) = reader.read(&mut chunk) {
            if n == 0 {
                break;
            }
            for &byte in &chunk[..n] {
                if byte == b'\n' {
                    finish(&mut line, kind);
                    returned = false;
                    continue;
                }
                if returned && !line.is_empty() {
                    finish(&mut line, Line::Progress);
                }
                returned = byte == b'\r';
                if !returned {
                    line.push(byte);
                }
            }
            // Fortschritt sofort melden: Die Engine schickt das `\r` erst mit dem nächsten Stand.
            if !line.is_empty() {
                on_line(Line::Progress, &clean(&line));
            }
        }
        if !line.is_empty() {
            finish(&mut line, kind);
        }
    })
}

/// Das Protokoll beginnt bei jedem Start neu, so sammelt sich nichts an.
pub fn spawn(
    mut command: Command,
    exe: &Path,
    log: &Log,
    log_file: &Path,
    on_line: OnLine,
) -> Result<Running> {
    lock(log).clear();
    let file = Arc::new(Mutex::new(File::create(log_file)?));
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
    job::lower_gpu_priority(&child);
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    let readers = vec![
        capture(out, Line::Out, log.clone(), file.clone(), on_line.clone()),
        capture(err, Line::Err, log.clone(), file, on_line),
    ];
    Ok(Running {
        child,
        _job: job,
        readers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_progress_from_log_lines() {
        let dir = tempfile::tempdir().unwrap();
        let file = Arc::new(Mutex::new(File::create(dir.path().join("l")).unwrap()));
        let log = Log::default();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        let on_line: OnLine = Arc::new(move |kind, text| {
            if kind == Line::Progress {
                lock(&sink).push(text.to_string());
            }
        });
        let data: &[u8] = b"eins\r\n\r 1/2 - 3.00s/it\x1b[K\r 2/2 - 3.00s/it\x1b[K\nzwei";
        capture(data, Line::Out, log.clone(), file, on_line)
            .join()
            .unwrap();
        let lines: Vec<_> = lock(&log).iter().cloned().collect();
        assert_eq!(lines, ["eins", " 2/2 - 3.00s/it", "zwei"]);
        assert!(lock(&seen).contains(&" 1/2 - 3.00s/it".to_string()));
    }
}
