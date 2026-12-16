//! Zusätzliche Argumente des Users: zerlegen und auf gesperrte Optionen prüfen.

use crate::error::{AppError, Result};

pub struct Rules {
    /// Setzt die App selbst.
    pub reserved: &'static [&'static str],
    /// Namensteile von Optionen, die eine Verbindung öffnen könnten. Geprüft wird auf
    /// Teile, damit auch neue Varianten auffallen.
    pub network_parts: &'static [&'static str],
    pub network_short: &'static [&'static str],
}

impl Rules {
    pub fn parse(&self, text: &str) -> Result<Vec<String>> {
        let args = split(text)?;
        for arg in &args {
            let name = arg.split('=').next().unwrap_or("");
            if self.reserved.contains(&name) {
                return Err(AppError::new("reserved_argument", arg));
            }
            let name = name.to_lowercase().replace('_', "-");
            if name.starts_with('-')
                && (self.network_short.contains(&name.as_str())
                    || self.network_parts.iter().any(|part| name.contains(part)))
            {
                return Err(AppError::new("network_argument", arg));
            }
        }
        Ok(args)
    }
}

/// Trennt an Leerzeichen, Anführungszeichen halten Teile zusammen.
/// Backslashes bleiben unverändert, weil sie in Windows-Pfaden vorkommen.
fn split(text: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    let mut current: Option<String> = None;
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                current.get_or_insert_default();
            }
            c if c.is_whitespace() && !quoted => out.extend(current.take()),
            c => current.get_or_insert_default().push(c),
        }
    }
    if quoted {
        return Err(AppError::new("unclosed_quote", text));
    }
    out.extend(current);
    Ok(out)
}
