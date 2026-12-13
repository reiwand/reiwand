#[path = "whole/mod.rs"]
mod whole;

use std::path::{Path, PathBuf};
use std::process::Command;

fn has_gpu() -> bool {
    reiwand_render::Renderer::shared().is_ok() || std::env::var_os("REIWAND_REQUIRE_GPU").is_some()
}

fn ctl(home: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_reiwand-ctl"));
    command
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("REIWAND_PRIVATE_BUS_ONLY", "1")
        .env("LANG", "C.UTF-8");
    command
}

fn wav(path: &Path, rate: u32, samples: &[i16]) {
    let data = (samples.len() * 2) as u32;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + data).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend([1u16, 1].iter().flat_map(|v| v.to_le_bytes()));
    bytes.extend(rate.to_le_bytes());
    bytes.extend((rate * 2).to_le_bytes());
    bytes.extend([2u16, 16].iter().flat_map(|v| v.to_le_bytes()));
    bytes.extend(b"data");
    bytes.extend(data.to_le_bytes());
    bytes.extend(samples.iter().flat_map(|s| s.to_le_bytes()));
    std::fs::write(path, bytes).unwrap();
}

fn kicks(rate: u32) -> Vec<i16> {
    let kick = |i: usize| {
        let t = i as f64 / f64::from(rate);
        let wave = (std::f64::consts::TAU * 60.0 * t).sin() * (-(t % 0.5) * 12.0).exp();
        if t >= 0.3 { (wave * 30_000.0) as i16 } else { 0 }
    };
    (0..2 * rate as usize).map(kick).collect()
}

fn lamp(home: &Path) -> PathBuf {
    let folder = home.join("lamp");
    assert!(ctl(home).args(["scene", "new"]).arg(&folder).output().unwrap().status.success());
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join("scene.json")).unwrap()).unwrap();
    doc["canvas"]["size"] = serde_json::json!([32, 18]);
    doc["canvas"]["background"] = serde_json::json!("#000000");
    let bass = serde_json::json!({ "audio": "bass", "kind": "relative", "unit": "db" });
    doc["layers"] = serde_json::json!([{ "id": "lamp", "type": "solid",
        "color": "#ffffff", "opacity": bass }]);
    std::fs::write(folder.join("scene.json"), whole::scene(&doc.to_string())).unwrap();
    folder
}

fn render(home: &Path, folder: &Path, name: &str, audio: Option<&Path>) -> Vec<Vec<u8>> {
    let mut command = ctl(home);
    command.args(["scene", "render"]).arg(folder).arg("-o").arg(home.join(name));
    command.args(["--time-of-day", "12:00", "--frames", "24", "--fps", "30"]);
    if let Some(audio) = audio {
        command.arg("--audio").arg(audio);
    }
    let done = command.output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let written = String::from_utf8(done.stdout).unwrap();
    written.lines().map(|f| image::open(f).unwrap().to_rgba8().into_raw()).collect()
}

#[test]
fn a_sound_file_moves_the_scene_the_same_way_every_time_and_silence_stays_without_one() {
    if !has_gpu() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let folder = lamp(home.path());
    let track = home.path().join("kicks.wav");
    wav(&track, 44_100, &kicks(44_100));
    let quiet = render(home.path(), &folder, "quiet.png", None);
    let heard = render(home.path(), &folder, "heard.png", Some(&track));
    let again = render(home.path(), &folder, "again.png", Some(&track));
    assert_eq!(quiet.len(), 24);
    assert!(
        quiet.iter().flatten().enumerate().all(|(i, &v)| i % 4 == 3 || v == 0),
        "silence without --audio"
    );
    assert_ne!(quiet, heard, "the kicks light the lamp");
    assert_eq!(heard[..8], quiet[..8], "the track is silent until 0.3 s");
    assert_eq!(heard, again, "the same bytes twice");
    let missing = ctl(home.path())
        .args(["scene", "render"])
        .arg(&folder)
        .arg("-o")
        .arg(home.path().join("x.png"))
        .arg("--audio")
        .arg(home.path().join("nothing.wav"))
        .output()
        .unwrap();
    assert!(!missing.status.success() && String::from_utf8_lossy(&missing.stderr).contains("nothing.wav"));
}

#[test]
fn a_simulated_render_hears_the_track_from_second_0_up_to_its_time() {
    if !has_gpu() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let folder = lamp(home.path());
    let track = home.path().join("kicks.wav");
    wav(&track, 44_100, &kicks(44_100));
    let mut command = ctl(home.path());
    command.args(["scene", "render"]).arg(&folder).arg("-o").arg(home.path().join("lit.png"));
    command
        .args(["--time-of-day", "12:00", "--time", "0.4", "--simulate", "--fps", "30", "--audio"])
        .arg(&track);
    let done = command.output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let lit = image::open(home.path().join("lit.png")).unwrap().to_rgba8();
    assert!(lit.pixels().any(|p| p.0[0] > 0), "the kick at 0.3 s lights the lamp");
}

#[test]
fn a_script_of_a_render_hears_the_track() {
    if !has_gpu() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let folder = lamp(home.path());
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join("scene.json")).unwrap()).unwrap();
    doc["layers"][0]["opacity"] = serde_json::json!(0);
    doc["scripts"] =
        serde_json::json!([{ "path": "glow.js", "uses": ["audio"], "events": [], "params": {} }]);
    std::fs::write(folder.join("scene.json"), whole::scene(&doc.to_string())).unwrap();
    let glow = "import { audio, scene } from \"reiwand\";\nexport function update() { scene.layer(\"lamp\").opacity = audio.level > 0 ? 1 : 0; }\n";
    std::fs::write(folder.join("glow.js"), glow).unwrap();
    let track = home.path().join("kicks.wav");
    wav(&track, 44_100, &kicks(44_100));
    let mut command = ctl(home.path());
    command.args(["scene", "render"]).arg(&folder).arg("-o").arg(home.path().join("lit.png"));
    command
        .args(["--time-of-day", "12:00", "--time", "0.5", "--simulate", "--fps", "30", "--audio"])
        .arg(&track);
    let done = command.output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let lit = image::open(home.path().join("lit.png")).unwrap().to_rgba8();
    assert!(lit.pixels().any(|p| p.0[0] > 0), "the script lights the lamp while the track plays");
}

#[test]
fn the_sound_layers_of_the_scene_are_heard_only_when_asked_and_the_same_way_every_time() {
    if !has_gpu() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let folder = lamp(home.path());
    let track = home.path().join("kicks.wav");
    wav(&track, 44_100, &kicks(44_100));
    let layer = serde_json::json!({ "kind": "sound", "file": track }).to_string();
    let added = ctl(home.path()).args(["scene", "act"]).arg(&folder).args(["add_layer", &layer]).output();
    assert!(added.unwrap().status.success());
    let shot = |name: &str, more: &[&str]| {
        let mut command = ctl(home.path());
        command.args(["scene", "render"]).arg(&folder).arg("-o").arg(home.path().join(name));
        let done = command.args(["--time-of-day", "12:00", "--fps", "30"]).args(more).output().unwrap();
        let said = String::from_utf8_lossy(&done.stderr).into_owned();
        (done.status.success(), image::open(home.path().join(name)).map(|i| i.to_rgba8().into_raw()), said)
    };
    let lit = |pixels: &[u8]| pixels.iter().enumerate().any(|(i, &v)| i % 4 != 3 && v > 0);
    let quiet = shot("quiet.png", &["--time", "1", "--simulate"]).1.unwrap();
    let heard = shot("heard.png", &["--time", "1", "--simulate", "--scene-sound"]).1.unwrap();
    let again = shot("again.png", &["--time", "1", "--simulate", "--scene-sound"]).1.unwrap();
    let looped = shot("looped.png", &["--time", "3", "--simulate", "--scene-sound"]).1.unwrap();
    assert!(!lit(&quiet), "silence without --scene-sound");
    assert!(
        lit(&heard) && lit(&looped),
        "the kicks of the sound layer light the lamp, also on its second turn"
    );
    assert_eq!(heard, again, "the same bytes twice");
    let (done, _, said) = shot("late.png", &["--time", "1", "--scene-sound"]);
    assert!(!done && said.contains("--simulate"), "{said}");
}
