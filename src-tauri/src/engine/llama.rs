use super::{Adapter, Launch, Param, Scope};
use crate::error::{AppError, Result};
use crate::models::{Format, Kind};
use crate::offline;
use serde_json::Value;
use std::process::Command;

pub struct Llama;

/// Diese Optionen setzt die App selbst. Sie halten die Engine lokal und geschützt.
const RESERVED: &[&str] = &[
    "-m",
    "--model",
    "--host",
    "--port",
    "--api-key",
    "--api-key-file",
];

/// Optionen, die etwas herunterladen, fremde Rechner einbinden oder Werkzeuge mit
/// Netzzugriff freischalten. Geprüft wird auf Namensteile, damit auch neue Varianten auffallen.
const NETWORK_PARTS: &[&str] = &[
    "url", "hf", "docker", "rpc", "mcp", "proxy", "tools", "agent",
];
const NETWORK_SHORT: &[&str] = &["-mu", "-mmu", "-dr", "-ag"];

fn uses_network(arg: &str) -> bool {
    let name = arg
        .split('=')
        .next()
        .unwrap_or("")
        .to_lowercase()
        .replace('_', "-");
    name.starts_with('-')
        && (NETWORK_SHORT.contains(&name.as_str())
            || NETWORK_PARTS.iter().any(|part| name.contains(part)))
}

impl Adapter for Llama {
    fn id(&self) -> &'static str {
        "llama-server"
    }
    fn kinds(&self) -> &'static [Kind] {
        &[Kind::Text]
    }
    fn formats(&self) -> &'static [Format] {
        &[Format::Gguf]
    }
    fn health_path(&self) -> &'static str {
        "/health"
    }

    fn params(&self) -> Vec<Param> {
        let number = |key, scope, min, max, step, expert| Param {
            key,
            scope,
            number: true,
            min: Some(min),
            max,
            step: Some(step),
            expert,
        };
        let text = |key, expert| Param {
            key,
            scope: Scope::Load,
            number: false,
            min: None,
            max: None,
            step: None,
            expert,
        };
        vec![
            number("context", Scope::Load, 0.0, None, 1.0, false),
            text("gpu_layers", false),
            number("threads", Scope::Load, 1.0, None, 1.0, true),
            text("extra_args", true),
            number("temperature", Scope::Generate, 0.0, Some(5.0), 0.05, false),
            number("top_p", Scope::Generate, 0.0, Some(1.0), 0.01, true),
            number("max_tokens", Scope::Generate, 1.0, None, 1.0, false),
        ]
    }

    fn command(&self, launch: &Launch) -> Result<Command> {
        let mut cmd = Command::new(launch.exe);
        offline::seal(&mut cmd);
        cmd.arg("--model").arg(launch.model);
        cmd.args(["--host", "127.0.0.1", "--port", &launch.port.to_string()]);
        cmd.args(["--offline", "--parallel", "1"]);
        // Als Umgebungsvariable, damit der Schlüssel nicht in der Prozessliste steht.
        cmd.env("LLAMA_API_KEY", launch.key);
        for (key, flag) in [
            ("context", "--ctx-size"),
            ("gpu_layers", "--n-gpu-layers"),
            ("threads", "--threads"),
        ] {
            match launch.params.get(key) {
                None | Some(Value::Null) => {}
                // "auto" ist das Standardverhalten der Engine.
                Some(Value::String(s)) if s.trim().is_empty() || s.trim() == "auto" => {}
                Some(Value::String(s)) => {
                    cmd.arg(flag).arg(s.trim());
                }
                Some(v) => {
                    cmd.arg(flag).arg(v.to_string());
                }
            }
        }
        if let Some(extra) = launch.params.get("extra_args").and_then(Value::as_str) {
            let args = split_args(extra)?;
            if let Some(a) = args
                .iter()
                .find(|a| RESERVED.contains(&a.split('=').next().unwrap_or("")))
            {
                return Err(AppError::new("reserved_argument", a));
            }
            if let Some(a) = args.iter().find(|a| uses_network(a)) {
                return Err(AppError::new("network_argument", a));
            }
            cmd.args(args);
        }
        Ok(cmd)
    }
}

/// Trennt an Leerzeichen, Anführungszeichen halten Teile zusammen.
/// Backslashes bleiben unverändert, weil sie in Windows-Pfaden vorkommen.
fn split_args(text: &str) -> Result<Vec<String>> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::Path;

    fn args(params: Value) -> Result<Vec<String>> {
        let cmd = Llama.command(&Launch {
            exe: Path::new("e.exe"),
            model: Path::new("C:/a b.gguf"),
            params: params.as_object().unwrap(),
            port: 1234,
            key: "geheim",
        })?;
        Ok(cmd.get_args().map(|a| a.to_string_lossy().into()).collect())
    }

    #[test]
    fn builds_arguments() {
        let a = args(json!({"context": 4096, "gpu_layers": "auto", "threads": null})).unwrap();
        assert!(a.windows(2).any(|w| w == ["--ctx-size", "4096"]));
        assert!(a.windows(2).any(|w| w == ["--host", "127.0.0.1"]));
        assert!(!a.contains(&"--n-gpu-layers".to_string()));
        assert!(!a.iter().any(|x| x.contains("geheim")));
        let a = args(json!({"extra_args": r#"--x "C:\a b\c" -y"#})).unwrap();
        assert_eq!(a[a.len() - 3..], ["--x", r"C:\a b\c", "-y"]);
    }

    #[test]
    fn protects_reserved_arguments() {
        for bad in ["--host 0.0.0.0", "--port=1", "-v --api-key x"] {
            let err = args(json!({ "extra_args": bad })).unwrap_err();
            assert_eq!(err.code, "reserved_argument");
        }
        assert!(args(json!({"extra_args": "\"offen"})).is_err());
    }

    #[test]
    fn refuses_network_arguments() {
        for bad in [
            "-hf a/b",
            "--model-url=http://x",
            "--rpc 10.0.0.1:1",
            "--spec-draft-hf a/b",
            "--ui_mcp_proxy",
            "-mu x",
            "--tools all",
        ] {
            let err = args(json!({ "extra_args": bad })).unwrap_err();
            assert_eq!(err.code, "network_argument", "{bad}");
        }
        let ok = r#"--flash-attn on --cache-type-k q8_0 --chat-template-file "C:\url\hf.txt""#;
        assert!(args(json!({ "extra_args": ok })).is_ok());
    }
}
