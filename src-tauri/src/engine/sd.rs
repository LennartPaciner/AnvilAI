//! Videos über `sd-cli` aus stable-diffusion.cpp. Das Programm läuft pro Auftrag
//! einmal und beendet sich danach, der Speicher ist dann wieder frei.

use super::args::Rules;
use super::{Adapter, Param, Scope, Server};
use crate::error::{AppError, Result};
use crate::models::{Format, Kind};
use crate::offline;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct SdCli;

const RULES: Rules = Rules {
    reserved: &[
        "-M",
        "--mode",
        "-o",
        "--output",
        "-p",
        "--prompt",
        "-m",
        "--model",
        "--diffusion-model",
        "--script",
    ],
    network_parts: &["rpc", "autodl", "download", "url"],
    network_short: &[],
};

/// Rolle eines Teils in den Vorlagen und die passende Option.
const PARTS: &[(&str, &str)] = &[
    ("vae", "--vae"),
    ("audio_vae", "--audio-vae"),
    ("text_encoder", "--t5xxl"),
    ("llm", "--llm"),
];

pub struct Request<'a> {
    pub exe: &'a Path,
    pub model: &'a Path,
    /// Alle Teile stecken schon in der Modelldatei.
    pub complete: bool,
    pub parts: &'a [(String, PathBuf)],
    /// Datei und Stärke.
    pub loras: &'a [(PathBuf, f64)],
    pub image: Option<&'a Path>,
    pub prompt: &'a str,
    pub params: &'a Map<String, Value>,
    pub seed: u64,
    /// So viel RAM in Byte dürfen die Gewichte belegen. Der Rest kommt bei Bedarf von der Platte.
    pub max_ram: u64,
    pub output: &'a Path,
}

/// LoRAs aus den Werten eines Modells: `lora.<modell>` nennt die Stärke. `part.lora` stammt
/// aus der ersten Fassung mit nur einer LoRA und gilt, bis der User die Auswahl ändert.
pub fn chosen_loras(params: &Map<String, Value>) -> Vec<(i64, f64)> {
    let mut out: Vec<(i64, f64)> = params
        .iter()
        .filter_map(|(key, v)| Some((key.strip_prefix("lora.")?.parse().ok()?, v.as_f64()?)))
        .collect();
    if let Some(id) = params.get("part.lora").and_then(Value::as_i64)
        && !out.iter().any(|(other, _)| *other == id)
    {
        out.push((id, 1.0));
    }
    out
}

/// Die Engine sucht LoRAs nur in einem Ordner, nimmt darunter aber Unterordner an.
/// Deshalb der engste Ordner, der alle enthält.
fn common_dir(loras: &[(PathBuf, f64)]) -> Result<Option<PathBuf>> {
    let mut dirs = loras.iter().filter_map(|(path, _)| path.parent());
    let Some(mut common) = dirs.next().map(Path::to_path_buf) else {
        return Ok(None);
    };
    for dir in dirs {
        while !dir.starts_with(&common) {
            if !common.pop() {
                return Err(AppError::new("lora_drives", dir.display()));
            }
        }
    }
    Ok(Some(common))
}

pub fn video_command(r: &Request) -> Result<Command> {
    let mut cmd = Command::new(r.exe);
    offline::seal(&mut cmd);
    cmd.args(["-M", "vid_gen"]);
    let model_flag = if r.complete {
        "--model"
    } else {
        "--diffusion-model"
    };
    cmd.arg(model_flag).arg(r.model);
    for (role, path) in r.parts {
        if let Some((_, flag)) = PARTS.iter().find(|(name, _)| name == role) {
            cmd.arg(flag).arg(path);
        }
    }

    let mut prompt = r.prompt.to_string();
    if let Some(dir) = common_dir(r.loras)? {
        for (path, strength) in r.loras {
            // Die Engine trennt am Doppelpunkt, deshalb nie den ganzen Pfad in den Prompt.
            let name = path.strip_prefix(&dir).unwrap_or(path);
            prompt += &format!("<lora:{}:{strength}>", name.display());
        }
        cmd.arg("--lora-model-dir").arg(dir);
    }
    cmd.arg("--prompt").arg(prompt);
    if let Some(image) = r.image {
        cmd.arg("--init-img").arg(image);
    }

    for (key, flag) in [
        ("width", "--width"),
        ("height", "--height"),
        ("fps", "--fps"),
        ("steps", "--steps"),
        ("cfg_scale", "--cfg-scale"),
        ("flow_shift", "--flow-shift"),
    ] {
        if let Some(v) = r.params.get(key).filter(|v| v.is_number()) {
            cmd.arg(flag).arg(v.to_string());
        }
    }
    let number = |key: &str| r.params.get(key).and_then(Value::as_f64);
    if let Some(seconds) = number("seconds") {
        // 16 ist der Standard der Engine. Sie rundet die Bildanzahl passend zum Modell auf.
        let frames = (seconds * number("fps").unwrap_or(16.0)).round().max(1.0);
        cmd.arg("--video-frames").arg(format!("{frames}"));
    }
    cmd.arg("--seed").arg(r.seed.to_string());
    // Zufallszahlen vom Prozessor, damit ein Seed nicht von der Grafikkarte abhängt.
    // Gewichte im RAM, weil Videomodelle selten ganz in den VRAM passen.
    cmd.args(["--rng", "cpu", "--offload-to-cpu"]);
    // Negativ heißt: so viele GB freien VRAM für Desktop und andere Programme übrig lassen.
    cmd.args(["--max-vram", "-1"]);
    let max_ram = r.max_ram as f64 / (1u64 << 30) as f64;
    cmd.arg("--max-ram").arg(format!("{max_ram:.1}"));
    if let Some(extra) = r.params.get("extra_args").and_then(Value::as_str) {
        cmd.args(RULES.parse(extra)?);
    }
    cmd.arg("--output").arg(r.output);
    Ok(cmd)
}

/// Liest „3/20“ aus einer Fortschrittszeile. Ladebalken (MB/s) zählen nicht.
pub fn progress(line: &str) -> Option<(u32, u32)> {
    if !["s/it", "it/s", "first step"]
        .iter()
        .any(|unit| line.contains(unit))
    {
        return None;
    }
    let head = line.split(" - ETA ").next()?;
    let (counts, _) = head.rsplit_once(" - ")?;
    let (step, steps) = counts.split_whitespace().last()?.split_once('/')?;
    Some((step.parse().ok()?, steps.parse().ok()?))
}

impl Adapter for SdCli {
    fn id(&self) -> &'static str {
        "sd-cli"
    }
    fn kinds(&self) -> &'static [Kind] {
        &[Kind::Video]
    }
    fn formats(&self) -> &'static [Format] {
        &[Format::Gguf, Format::Safetensors]
    }
    fn server(&self) -> Option<&dyn Server> {
        None
    }
    fn version(&self, output: &str) -> Option<String> {
        output
            .lines()
            .find_map(|l| l.trim().strip_prefix("stable-diffusion.cpp version "))
            .map(|v| v.trim().to_string())
    }

    fn params(&self) -> Vec<Param> {
        let number = |key, min, max, step, expert| Param {
            key,
            scope: Scope::Generate,
            number: true,
            min: Some(min),
            max,
            step: Some(step),
            expert,
        };
        vec![
            number("seconds", 0.1, None, 0.1, false),
            number("width", 64.0, None, 32.0, false),
            number("height", 64.0, None, 32.0, false),
            number("steps", 1.0, None, 1.0, false),
            number("seed", 0.0, Some(4294967295.0), 1.0, false),
            number("cfg_scale", 0.0, None, 0.1, true),
            number("flow_shift", 0.0, None, 0.1, true),
            number("fps", 1.0, None, 1.0, true),
            Param {
                key: "extra_args",
                scope: Scope::Generate,
                number: false,
                min: None,
                max: None,
                step: None,
                expert: true,
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn args(params: Value, loras: &[(PathBuf, f64)]) -> Result<Vec<String>> {
        let cmd = video_command(&Request {
            exe: Path::new("e.exe"),
            model: Path::new("C:/a b.gguf"),
            complete: false,
            parts: &[
                ("llm".into(), "C:/l.gguf".into()),
                ("vae".into(), "C:/v.safetensors".into()),
            ],
            loras,
            image: None,
            prompt: "Ein \"Hund\" läuft",
            params: params.as_object().unwrap(),
            seed: 7,
            max_ram: 25 << 30,
            output: Path::new("C:/o.avi"),
        })?;
        Ok(cmd.get_args().map(|a| a.to_string_lossy().into()).collect())
    }

    fn has(args: &[String], pair: [&str; 2]) -> bool {
        args.windows(2).any(|w| w == pair)
    }

    #[test]
    fn builds_video_arguments() {
        let params = json!({"seconds": 2, "fps": 24, "width": 864, "cfg_scale": 1.0});
        let a = args(params, &[]).unwrap();
        assert!(has(&a, ["--diffusion-model", "C:/a b.gguf"]));
        assert!(has(&a, ["--llm", "C:/l.gguf"]));
        assert!(has(&a, ["--video-frames", "48"]));
        assert!(has(&a, ["--prompt", "Ein \"Hund\" läuft"]));
        assert!(has(&a, ["--seed", "7"]));
        assert!(has(&a, ["--max-ram", "25.0"]));
        assert!(has(&a, ["--max-vram", "-1"]));
        assert!(!a.contains(&"--height".to_string()));
    }

    #[test]
    fn lora_goes_by_name_not_by_path() {
        let a = args(json!({}), &[(r"C:\x\turbo.safetensors".into(), 1.0)]).unwrap();
        assert!(has(&a, ["--lora-model-dir", r"C:\x"]));
        assert!(a.iter().any(|x| x.ends_with("<lora:turbo.safetensors:1>")));
    }

    #[test]
    fn loras_from_different_folders_share_a_parent() {
        let a = args(
            json!({}),
            &[
                (r"C:\KI\Modelle\turbo.safetensors".into(), 1.0),
                (r"C:\KI\LoRA\stil.safetensors".into(), 0.7),
            ],
        )
        .unwrap();
        assert!(has(&a, ["--lora-model-dir", r"C:\KI"]));
        let tags = r"<lora:Modelle\turbo.safetensors:1><lora:LoRA\stil.safetensors:0.7>";
        assert!(a.iter().any(|x| x.ends_with(tags)), "{a:?}");

        let drives = [
            (r"C:\a.safetensors".into(), 1.0),
            (r"D:\b.safetensors".into(), 1.0),
        ];
        assert_eq!(args(json!({}), &drives).unwrap_err().code, "lora_drives");
    }

    #[test]
    fn reads_loras_from_model_values() {
        let read = |v: Value| chosen_loras(v.as_object().unwrap());
        let both = json!({"lora.3": 0.5, "lora.4": 1, "part.lora": 3, "part.vae": 9});
        assert_eq!(read(both), [(3, 0.5), (4, 1.0)]);
        assert_eq!(read(json!({"part.lora": 3, "steps": 8})), [(3, 1.0)]);
    }

    #[test]
    fn refuses_dangerous_arguments() {
        for (bad, code) in [
            ("-o C:/x", "reserved_argument"),
            ("--autodl on", "network_argument"),
            ("--rpc-servers 1.2.3.4:5", "network_argument"),
        ] {
            let err = args(json!({ "extra_args": bad }), &[]).unwrap_err();
            assert_eq!(err.code, code, "{bad}");
        }
        assert!(args(json!({"extra_args": "--vae-tiling"}), &[]).is_ok());
    }

    #[test]
    fn reads_progress() {
        let line = "|=====>      |  3/20 -   4.23s/it - ETA 01:12";
        assert_eq!(progress(line), Some((3, 20)));
        assert_eq!(progress("|>    | 0/8 - first step"), Some((0, 8)));
        assert_eq!(progress("|####  | 300/900 - 812.00MB/s"), None);
        assert_eq!(progress("[INFO ] sampling completed, taking 4.2s"), None);
    }

    #[test]
    fn reads_version() {
        let text = "stable-diffusion.cpp version master-1248-c48ce01, commit c48ce01\n";
        let version = SdCli.version(text).unwrap();
        assert_eq!(version, "master-1248-c48ce01, commit c48ce01");
        assert!(SdCli.version("version: 1").is_none());
    }
}
