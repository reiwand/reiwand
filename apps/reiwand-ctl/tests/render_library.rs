#[path = "whole/mod.rs"]
mod whole;

use reiwand_editor::rehearsal::{RenderInputs, render};
use reiwand_render::BirthsInput;
use reiwand_scene::{BirthAsked, BirthGiven, BirthInputs, Quality};
use std::path::{Path, PathBuf};
use std::process::Command;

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

fn fog(home: &Path) -> PathBuf {
    let folder = home.join("fog");
    assert!(ctl(home).args(["scene", "new"]).arg(&folder).output().unwrap().status.success());
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.join("scene.json")).unwrap()).unwrap();
    doc["canvas"]["size"] = serde_json::json!([160, 80]);
    doc["canvas"]["background"] = serde_json::json!("#000000");
    doc["particles"] = serde_json::json!({ "fog": { "capacity": 2048, "seed": 3,
        "emitters": [{ "shape": { "box": { "from": [0, 0], "to": [160, 80] } }, "rate": 900 }],
        "init": { "life": [0.2, 0.9], "speed": [5, 40], "angle": [0, 360], "size": [6, 14],
            "color": ["#ff303080", "#3060ff60"] } } });
    doc["layers"] =
        serde_json::json!([{ "id": "f", "type": "particles", "system": "fog", "blend": "normal" }]);
    std::fs::write(folder.join("scene.json"), whole::scene(&doc.to_string())).unwrap();
    folder
}

fn inputs(dir: &Path, births: BirthsInput) -> RenderInputs {
    RenderInputs {
        dir: dir.to_owned(),
        time: 1.0,
        simulate: true,
        frames: 1,
        fps: 30,
        size: 160,
        screen: None,
        pointer: None,
        click: false,
        audio: None,
        scene_sound: false,
        media: None,
        wall: Some(reiwand_render::on_today(43_200.0)),
        seed: None,
        quality: Quality::Q3,
        battery: false,
        calm: false,
        language: None,
        births,
        heard: Vec::new(),
    }
}

struct Told(fn(&BirthAsked<'_>) -> BirthGiven, u64);

impl BirthInputs for Told {
    fn birth(&mut self, asked: &BirthAsked<'_>) -> BirthGiven {
        assert_eq!((asked.system, asked.emitter, asked.count, asked.parent), ("fog", 0, self.1, None));
        self.1 += 1;
        (self.0)(asked)
    }
}

#[test]
fn the_library_render_is_the_render_of_the_command_and_takes_births() {
    if reiwand_render::Renderer::shared().is_err() && std::env::var_os("REIWAND_REQUIRE_GPU").is_none() {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let folder = fog(home.path());
    let out = home.path().join("out.png");
    let done = ctl(home.path())
        .args(["scene", "render"])
        .arg(&folder)
        .arg("-o")
        .arg(&out)
        .args(["--time-of-day", "12:00", "--time", "1", "--simulate", "--size", "160"])
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let command = image::open(&out).unwrap().to_rgba8();
    let own = render(&inputs(&folder, BirthsInput::default())).unwrap().frames.remove(0);
    assert!(own.pixels().any(|p| p.0[0] > 40), "the fog is drawn");
    assert_eq!(command.as_raw(), own.as_raw(), "the library and the command draw the same bytes");
    let silent = BirthsInput::new(Told(|_| BirthGiven::default(), 0));
    let same = render(&inputs(&folder, silent)).unwrap().frames.remove(0);
    assert_eq!(own.as_raw(), same.as_raw(), "a source that answers nothing changes no byte");
    let origin = BirthsInput::new(Told(
        |_| BirthGiven { place: Some([0.0, 0.0, 0.0]), speed: Some([0.0; 3]), ..BirthGiven::default() },
        0,
    ));
    let held = render(&inputs(&folder, origin)).unwrap().frames.remove(0);
    assert!(
        held.get_pixel(80, 40).0[..3].iter().any(|v| *v > 40),
        "every birth sits on the middle of the emitter"
    );
    let near = |x: u32, y: u32| x.abs_diff(80) < 12 && y.abs_diff(40) < 12;
    assert!(held.enumerate_pixels().all(|(x, y, p)| near(x, y) || p.0[..3] == [0, 0, 0]));
    let other = render(&RenderInputs { seed: Some(77), ..inputs(&folder, BirthsInput::default()) }).unwrap();
    assert_ne!(own.as_raw(), other.frames[0].as_raw(), "another seed draws other births");
}
