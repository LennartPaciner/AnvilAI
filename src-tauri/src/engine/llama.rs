use super::args::Rules;
use super::{Adapter, Launch, Param, Scope, Server};
use crate::error::Result;
use crate::models::{Format, Kind};
use crate::offline;
use serde_json::Value;
use std::process::Command;

pub struct Llama;

/// Gesperrt ist, was die Engine lokal und geschützt hält, etwas herunterlädt, fremde
/// Rechner einbindet oder Werkzeuge mit Netzzugriff freischaltet.
const RULES: Rules = Rules {
    reserved: &[
        "-m",
        "--model",
        "--host",
        "--port",
        "--api-key",
        "--api-key-file",
    ],
    network_parts: &[
        "url", "hf", "docker", "rpc", "mcp", "proxy", "tools", "agent",
    ],
    network_short: &["-mu", "-mmu", "-dr", "-ag"],
};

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
    fn server(&self) -> Option<&dyn Server> {
        Some(self)
    }
    fn version(&self, output: &str) -> Option<String> {
        output
            .lines()
            .find_map(|l| l.trim().strip_prefix("version:"))
            .map(|v| v.trim().to_string())
    }

    fn params(&self) -> Vec<Param> {
        let number = |key, scope, min, max, step, expert| Param {
            key,
            scope,
            kinds: &[],
            number: true,
            min: Some(min),
            max,
            step: Some(step),
            expert,
        };
        let text = |key, expert| Param {
            key,
            scope: Scope::Load,
            kinds: &[],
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
}

impl Server for Llama {
    fn health_path(&self) -> &'static str {
        "/health"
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
            cmd.args(RULES.parse(extra)?);
        }
        Ok(cmd)
    }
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
