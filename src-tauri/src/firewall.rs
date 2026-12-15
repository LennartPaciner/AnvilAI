//! Optionale Sperre durch die Windows-Firewall. Sie gilt auch dann, wenn eine Engine
//! sich nicht an den Offline-Modus hält. Verkehr innerhalb des PCs filtert Windows nicht.
//!
//! Der Zustand steht nur in Windows, nicht in unserer Datenbank. So zeigt die App
//! immer, was wirklich gilt. Lesen geht ohne, Ändern nur mit Administratorrechten.

use crate::error::{AppError, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, WAIT_OBJECT_0};
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwPolicy2, NET_FW_ACTION_BLOCK, NET_FW_PROFILE_TYPE2, NET_FW_RULE_DIR_OUT, NetFwPolicy2,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{BSTR, HSTRING, PCWSTR, w};

const GROUP: &str = "AnvilAI";

#[derive(Debug, Clone, Serialize)]
pub struct Target {
    path: PathBuf,
    blocked: bool,
}

#[derive(Debug, Serialize)]
pub struct Status {
    /// Ist die Windows-Firewall im aktuellen Netzwerk überhaupt eingeschaltet?
    active: bool,
    targets: Vec<Target>,
}

fn rule_name(path: &Path) -> String {
    format!("AnvilAI offline: {}", path.display())
}

/// Einheitliche Schreibweise, damit Regel und Abfrage denselben Pfad meinen.
fn normalize(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.into())
}

struct Com(bool);

impl Com {
    fn init() -> Self {
        // SAFETY: Jeder erfolgreiche Aufruf wird in Drop genau einmal ausgeglichen.
        Com(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: siehe init
            unsafe { CoUninitialize() }
        }
    }
}

pub fn status(programs: &[PathBuf]) -> Result<Status> {
    let err = |e: windows::core::Error| AppError::new("firewall_read", e);
    let _com = Com::init();
    // SAFETY: reine COM-Abfragen, `_com` lebt länger als alle Objekte.
    unsafe {
        let policy: INetFwPolicy2 =
            CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER).map_err(err)?;
        let current = policy.CurrentProfileTypes().map_err(err)?;
        let mut active = true;
        for bit in [1, 2, 4] {
            if current & bit != 0 {
                let on = policy
                    .get_FirewallEnabled(NET_FW_PROFILE_TYPE2(bit))
                    .map_err(err)?;
                active &= on.as_bool();
            }
        }
        let rules = policy.Rules().map_err(err)?;
        let blocks = |path: &Path| -> windows::core::Result<bool> {
            let rule = rules.Item(&BSTR::from(rule_name(path)))?;
            let program = String::from_utf16_lossy(&rule.ApplicationName()?);
            Ok(rule.Enabled()?.as_bool()
                && rule.Action()? == NET_FW_ACTION_BLOCK
                && rule.Direction()? == NET_FW_RULE_DIR_OUT
                && program.eq_ignore_ascii_case(&path.to_string_lossy()))
        };
        let targets = programs
            .iter()
            .map(|p| {
                let path = normalize(p);
                Target {
                    // Ein Fehler heißt hier: Es gibt keine solche Regel.
                    blocked: blocks(&path).unwrap_or(false),
                    path,
                }
            })
            .collect();
        Ok(Status { active, targets })
    }
}

/// Text für PowerShell in einfachen Anführungszeichen. PowerShell behandelt auch
/// typografische Anführungszeichen als Textende, deshalb werden alle verdoppelt.
fn quote(text: &str) -> String {
    let mut out = String::from("'");
    for c in text.chars() {
        out.push(c);
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{201b}') {
            out.push(c);
        }
    }
    out.push('\'');
    out
}

/// Ersetzt immer alle eigenen Regeln. Eine leere Liste entfernt die Sperre.
fn script(programs: &[PathBuf]) -> Result<String> {
    let mut steps = format!(
        "Get-NetFirewallRule -Group '{GROUP}' -ErrorAction SilentlyContinue | Remove-NetFirewallRule; "
    );
    for program in programs {
        let path = normalize(program);
        let text = path.to_string_lossy();
        // In Windows-Pfaden nicht erlaubt, würde aber den Programmaufruf aufbrechen.
        if text.contains('"') {
            return Err(AppError::new("firewall_failed", text));
        }
        steps += &format!(
            "New-NetFirewallRule -DisplayName {} -Group '{GROUP}' -Direction Outbound -Action Block -Profile Any -Program {} | Out-Null; ",
            quote(&rule_name(&path)),
            quote(&text),
        );
    }
    Ok(format!(
        "$ErrorActionPreference = 'Stop'; try {{ {steps}exit 0 }} catch {{ exit 1 }}"
    ))
}

/// Startet PowerShell mit Administratorrechten. Windows fragt den User vorher.
fn run_elevated(script: &str) -> Result<()> {
    let failed = |e: &dyn std::fmt::Display| AppError::new("firewall_failed", e);
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let exe = HSTRING::from(format!(
        r"{root}\System32\WindowsPowerShell\v1.0\powershell.exe"
    ));
    let args = HSTRING::from(format!(
        "-NoProfile -NonInteractive -ExecutionPolicy Bypass -Command \"{script}\""
    ));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(exe.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: Alle Zeiger bleiben bis zum Ende gültig, das Handle wird geschlossen.
    unsafe {
        if let Err(e) = ShellExecuteExW(&mut info) {
            return Err(if e.code() == ERROR_CANCELLED.to_hresult() {
                AppError::new("firewall_cancelled", "")
            } else {
                failed(&e)
            });
        }
        let waited = WaitForSingleObject(info.hProcess, 60_000);
        let mut code = 1;
        let read = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        if waited != WAIT_OBJECT_0 || read.is_err() || code != 0 {
            return Err(failed(&format!("exit code {code}")));
        }
    }
    Ok(())
}

pub fn set(programs: &[PathBuf], enabled: bool) -> Result<Status> {
    run_elevated(&script(if enabled { programs } else { &[] })?)?;
    // Nicht auf den Erfolg verlassen, sondern nachsehen.
    let status = status(programs)?;
    if status.targets.iter().any(|t| t.blocked != enabled) {
        return Err(AppError::new("firewall_failed", "verification"));
    }
    Ok(status)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn paths_cannot_break_out_of_the_script() {
        assert_eq!(quote(r"C:\it's"), r"'C:\it''s'");
        assert_eq!(quote("a\u{2019}b"), "'a\u{2019}\u{2019}b'");
        assert!(script(&[r#"C:\a" & calc".exe"#.into()]).is_err());
    }

    #[test]
    fn script_is_valid_powershell() {
        let script = script(&[r"C:\it's & (x) $env:TEMP\a.exe".into()]).unwrap();
        // Nur einlesen lassen, nicht ausführen.
        let check = format!(
            "$e = $null; [void][System.Management.Automation.Language.Parser]::ParseInput({}, [ref]$null, [ref]$e); exit $e.Count",
            quote(&script)
        );
        let status = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &check])
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(0));
    }

    #[test]
    fn unknown_program_is_not_blocked() {
        let s = status(&[r"C:\gibt\es\nicht.exe".into()]).unwrap();
        assert!(!s.targets[0].blocked);
    }
}
