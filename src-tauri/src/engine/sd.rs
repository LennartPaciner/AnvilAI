//! Bilder und Videos über `sd-cli` aus stable-diffusion.cpp. Das Programm läuft pro Auftrag
//! einmal und beendet sich danach, der Speicher ist dann wieder frei.

use super::args::Rules;
use super::{Adapter, Param, Scope, Server};
use crate::error::{AppError, Result};
use crate::models::{Format, Kind, detect::Mode};
use crate::offline;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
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
        "--dgl-arg",
        "--dgl-input",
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
    ("clip_l", "--clip_l"),
    ("clip_g", "--clip_g"),
    ("vision_projector", "--llm_vision"),
];

/// Abläufe, die `sd-cli` nur als eigenes Skript kann. Die Vorlagen nennen sie beim Namen.
const SCRIPTS: &[(&str, &str)] = &[(
    "krea2-person",
    include_str!("../../resources/krea2-person.dgl"),
)];

/// Vorgegebene Bilder und was daraus übernommen wird.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reference {
    pub mode: Mode,
    pub images: Vec<PathBuf>,
    /// Nur beim Aufbau: 0 lässt das Bild fast unverändert, 1 übernimmt fast nichts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strength: Option<f64>,
}

/// Legt das Skript in den Datenordner. Es enthält keinen Prompt, der kommt beim Aufruf dazu.
pub fn write_script(name: &str, dir: &Path) -> Result<PathBuf> {
    let (_, text) = SCRIPTS
        .iter()
        .find(|(known, _)| *known == name)
        .ok_or_else(|| AppError::new("input_unavailable", name))?;
    std::fs::create_dir_all(dir)?;
    let path = dir.join(format!("{name}.dgl"));
    std::fs::write(&path, text)?;
    Ok(path)
}

pub struct Request<'a> {
    pub exe: &'a Path,
    pub kind: Kind,
    pub model: &'a Path,
    /// In der Modelldatei stecken schon weitere Teile. Die Engine liest sie nur dann mit.
    pub complete: bool,
    pub parts: &'a [(String, PathBuf)],
    /// Datei und Stärke.
    pub loras: &'a [(PathBuf, f64)],
    pub reference: Option<&'a Reference>,
    /// Statt der üblichen Optionen läuft dieses Skript.
    pub script: Option<&'a Path>,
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

/// Grenzen und eigene Zusatzargumente, gleich für beide Arten des Aufrufs.
fn finish(cmd: &mut Command, r: &Request) -> Result<()> {
    // Negativ heißt: so viele GB freien VRAM für Desktop und andere Programme übrig lassen.
    cmd.args(["--max-vram", "-1"]);
    let max_ram = r.max_ram as f64 / (1u64 << 30) as f64;
    cmd.arg("--max-ram").arg(format!("{max_ram:.1}"));
    if let Some(extra) = r.params.get("extra_args").and_then(Value::as_str) {
        cmd.args(RULES.parse(extra)?);
    }
    Ok(())
}

/// Das Skript bekommt alle Werte als `NAME=WERT`. Es hält die Gewichte selbst im RAM.
fn script_command(r: &Request, script: &Path) -> Result<Command> {
    let mut cmd = Command::new(r.exe);
    offline::seal(&mut cmd);
    cmd.args(["-M", "dgl"]).arg("--script").arg(script);
    let images = r.reference.map_or(&[][..], |x| &x.images);
    // Die Marken sagen dem Text-Encoder, welches Bild was zeigt. Die Person steht zuletzt.
    let marks = if images.len() > 1 {
        "<image:scene><image:subject>"
    } else {
        "<image:subject>"
    };
    let part = |role: &str| {
        r.parts
            .iter()
            .find(|(name, _)| name == role)
            .map(|(_, path)| path.display().to_string())
            .unwrap_or_default()
    };
    let text = |key: &str, default: &str| {
        let own = r.params.get(key).and_then(Value::as_str);
        own.unwrap_or(default).to_string()
    };
    let number = |key: &str, default: f64| {
        let own = r.params.get(key).and_then(Value::as_f64);
        own.unwrap_or(default).round().max(1.0) as u64
    };
    // Die Engine rechnet in Blöcken von 16 Pixeln, das Skript rundet nicht selbst.
    let size = |key: &str| number(key, 1024.0).div_ceil(16) * 16;
    let paths: Vec<_> = r.loras.iter().map(|(path, _)| path).collect();
    let strengths: Vec<_> = r.loras.iter().map(|(_, strength)| strength).collect();
    for (name, value) in [
        ("model_path", r.model.display().to_string()),
        ("text_path", part("llm")),
        ("vision_path", part("vision_projector")),
        ("vae_path", part("vae")),
        ("lora_paths", json!(paths).to_string()),
        ("lora_strengths", json!(strengths).to_string()),
        ("reference_paths", json!(images).to_string()),
        ("output_path", r.output.display().to_string()),
        ("prompt", format!("{marks}{}", r.prompt)),
        ("seed", r.seed.to_string()),
        ("width", size("width").to_string()),
        ("height", size("height").to_string()),
        ("steps", number("steps", 8.0).to_string()),
        ("method", text("sampler", "euler")),
        ("scheduler", text("scheduler", "simple")),
    ] {
        cmd.arg("--dgl-arg").arg(format!("{name}={value}"));
    }
    finish(&mut cmd, r)?;
    Ok(cmd)
}

pub fn command(r: &Request) -> Result<Command> {
    if let Some(script) = r.script {
        return script_command(r, script);
    }
    let mut cmd = Command::new(r.exe);
    offline::seal(&mut cmd);
    let video = r.kind == Kind::Video;
    cmd.args(["-M", if video { "vid_gen" } else { "img_gen" }]);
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
    if let Some(reference) = r.reference {
        match reference.mode {
            Mode::Start | Mode::Layout => {
                if let Some(image) = reference.images.first() {
                    cmd.arg("--init-img").arg(image);
                }
                if let Some(strength) = reference.strength.filter(|_| !video) {
                    cmd.arg("--strength")
                        .arg(strength.clamp(0.0, 1.0).to_string());
                }
            }
            Mode::Style | Mode::Person | Mode::Template => {
                for image in &reference.images {
                    cmd.arg("--ref-image").arg(image);
                }
            }
        }
    }

    for (key, flag) in [
        ("width", "--width"),
        ("height", "--height"),
        ("fps", "--fps"),
        ("steps", "--steps"),
        ("cfg_scale", "--cfg-scale"),
        ("flow_shift", "--flow-shift"),
    ] {
        // Bilder pro Sekunde kennt die Engine nur bei Videos.
        if key == "fps" && !video {
            continue;
        }
        if let Some(v) = r.params.get(key).filter(|v| v.is_number()) {
            cmd.arg(flag).arg(v.to_string());
        }
    }
    let number = |key: &str| r.params.get(key).and_then(Value::as_f64);
    for (key, flag) in [
        ("negative_prompt", "--negative-prompt"),
        ("sampler", "--sampling-method"),
        ("scheduler", "--scheduler"),
    ] {
        if let Some(v) = r.params.get(key).and_then(Value::as_str) {
            cmd.arg(flag).arg(v);
        }
    }
    if let Some(seconds) = number("seconds").filter(|_| video) {
        // 16 ist der Standard der Engine. Sie rundet die Bildanzahl passend zum Modell auf.
        let frames = (seconds * number("fps").unwrap_or(16.0)).round().max(1.0);
        cmd.arg("--video-frames").arg(format!("{frames}"));
    }
    cmd.arg("--seed").arg(r.seed.to_string());
    // Zufallszahlen vom Prozessor, damit ein Seed nicht von der Grafikkarte abhängt.
    // Gewichte im RAM, weil die Modelle selten ganz in den VRAM passen.
    cmd.args(["--rng", "cpu", "--offload-to-cpu"]);
    finish(&mut cmd, r)?;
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
        &[Kind::Image, Kind::Video]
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
            kinds: &[],
            number: true,
            min: Some(min),
            max,
            step: Some(step),
            expert,
        };
        let text = |key| Param {
            key,
            scope: Scope::Generate,
            kinds: &[],
            number: false,
            min: None,
            max: None,
            step: None,
            expert: true,
        };
        let video = |param| Param {
            kinds: &[Kind::Video],
            ..param
        };
        vec![
            video(number("seconds", 0.1, None, 0.1, false)),
            number("width", 64.0, None, 32.0, false),
            number("height", 64.0, None, 32.0, false),
            number("steps", 1.0, None, 1.0, false),
            number("seed", 0.0, Some(4294967295.0), 1.0, false),
            text("negative_prompt"),
            number("cfg_scale", 0.0, None, 0.1, true),
            number("flow_shift", 0.0, None, 0.1, true),
            video(number("fps", 1.0, None, 1.0, true)),
            text("sampler"),
            text("scheduler"),
            text("extra_args"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn args(params: Value, loras: &[(PathBuf, f64)]) -> Result<Vec<String>> {
        args_for(Kind::Video, params, loras)
    }

    fn args_for(kind: Kind, params: Value, loras: &[(PathBuf, f64)]) -> Result<Vec<String>> {
        full(kind, params, loras, None, None)
    }

    fn full(
        kind: Kind,
        params: Value,
        loras: &[(PathBuf, f64)],
        reference: Option<&Reference>,
        script: Option<&Path>,
    ) -> Result<Vec<String>> {
        let cmd = command(&Request {
            exe: Path::new("e.exe"),
            kind,
            model: Path::new("C:/a b.gguf"),
            complete: false,
            parts: &[
                ("llm".into(), "C:/l.gguf".into()),
                ("vae".into(), "C:/v.safetensors".into()),
            ],
            loras,
            reference,
            script,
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
    fn image_arguments_leave_video_values_out() {
        let params = json!({
            "seconds": 2, "fps": 24, "width": 1024, "steps": 8,
            "negative_prompt": "Text, Logo", "sampler": "euler",
        });
        let a = args_for(Kind::Image, params, &[]).unwrap();
        assert!(has(&a, ["-M", "img_gen"]));
        assert!(has(&a, ["--steps", "8"]));
        assert!(has(&a, ["--negative-prompt", "Text, Logo"]));
        assert!(has(&a, ["--sampling-method", "euler"]));
        for flag in ["--fps", "--video-frames", "--scheduler"] {
            assert!(!a.contains(&flag.to_string()), "{flag}");
        }
    }

    fn reference(mode: Mode, images: &[&str]) -> Reference {
        Reference {
            mode,
            images: images.iter().map(PathBuf::from).collect(),
            strength: (mode == Mode::Layout).then_some(0.6),
        }
    }

    #[test]
    fn images_go_to_the_matching_option() {
        let run = |kind, mode, images: &[&str]| {
            full(kind, json!({}), &[], Some(&reference(mode, images)), None).unwrap()
        };
        let a = run(Kind::Image, Mode::Layout, &["C:/a.png"]);
        assert!(has(&a, ["--init-img", "C:/a.png"]) && has(&a, ["--strength", "0.6"]));
        let a = run(Kind::Video, Mode::Start, &["C:/a.png"]);
        assert!(has(&a, ["--init-img", "C:/a.png"]));
        assert!(!a.contains(&"--strength".to_string()));
        let a = run(Kind::Image, Mode::Style, &["C:/a.png", "C:/b.png"]);
        assert!(has(&a, ["--ref-image", "C:/a.png"]) && has(&a, ["--ref-image", "C:/b.png"]));
        assert!(!a.contains(&"--init-img".to_string()));
    }

    #[test]
    fn person_runs_as_a_script() {
        let dir = tempfile::tempdir().unwrap();
        let script = write_script("krea2-person", dir.path()).unwrap();
        let params = json!({"width": 1000, "steps": 12, "cfg_scale": 1});
        let loras = [(PathBuf::from(r"C:\x\person.safetensors"), 1.0)];
        let two = reference(Mode::Person, &[r"C:\ort.png", r"C:\wer.png"]);
        let a = full(Kind::Image, params, &loras, Some(&two), Some(&script)).unwrap();
        assert!(has(&a, ["-M", "dgl"]));
        let value = |name: &str| {
            a.iter()
                .find_map(|x| x.strip_prefix(&format!("{name}=")))
                .unwrap_or_else(|| panic!("{name}"))
        };
        assert_eq!(value("lora_paths"), r#"["C:\\x\\person.safetensors"]"#);
        assert_eq!(value("lora_strengths"), "[1.0]");
        assert_eq!(value("reference_paths"), r#"["C:\\ort.png","C:\\wer.png"]"#);
        assert_eq!(
            value("prompt"),
            "<image:scene><image:subject>Ein \"Hund\" läuft"
        );
        assert_eq!(
            (value("width"), value("height"), value("steps")),
            ("1008", "1024", "12")
        );
        // Jeder übergebene Name muss im Skript stehen, sonst bricht die Engine ab.
        let text = std::fs::read_to_string(&script).unwrap();
        for pair in a.windows(2).filter(|w| w[0] == "--dgl-arg") {
            let name = pair[1].split('=').next().unwrap();
            assert!(text.contains(&format!("\n    {name} = ")), "{name}");
        }
        assert!(write_script("../x", dir.path()).is_err());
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
