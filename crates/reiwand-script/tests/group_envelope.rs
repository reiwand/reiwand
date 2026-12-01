use reiwand_scene::{AudioFrame, BANDS, Param, Scene};
use reiwand_script::{Frame, Limits, Script, Setup};
use serde_json::json;
use std::path::Path;

const SHOWN: [(f64, f32); 14] = [
    (0.25, 0.498),
    (0.5, 0.5),
    (0.75, 0.5),
    (1.0, 0.5),
    (1.25, 0.054),
    (1.5, 0.071),
    (1.75, 0.099),
    (2.0, 0.148),
    (2.25, 0.242),
    (2.5, 0.457),
    (2.75, 0.5),
    (3.0, 0.5),
    (3.25, 0.5),
    (3.5, 0.5),
];

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn the_group_envelope_example_gives_its_law_frame_by_frame() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/authoring/examples/group-envelope");
    let mut scene = Scene::from_json(&read(&folder.join("scene.json"))).unwrap();
    scene.read_files(|path: &str, _: usize| std::fs::read(folder.join(path))).unwrap();
    let params = &scene.scripts[0].params;
    let number = |id: &str| match params[id].default {
        Param::Number(n) => n,
        _ => panic!("{id}"),
    };
    let (reference, weight) = (number("reference"), number("weight"));
    let source = read(&folder.join("scripts/groups.js"));
    let setup = Setup::new(&scene, &[("scripts/groups.js".into(), source)], 7, ("en", &json!({})));
    let mut script = Script::load(&setup, Limits::default()).unwrap();
    let audio = AudioFrame { silent: false, ..AudioFrame::default() };
    let mut shown = Vec::new();
    for n in 0..=210 {
        let t = n as f64 / 60.0;
        let mut band = [0.0f32; BANDS];
        match n {
            0 => {}
            1..=60 => band[1] = reference,
            _ => band[13] = 0.25 * reference / weight,
        }
        let heard = [band, band];
        let frame = Frame { dt: 1.0 / 60.0, audio: Some(&audio), heard: &heard, ..Frame::at(t) };
        let out = script.update(&frame).unwrap();
        let Some(Param::Table(levels)) = out.effects["meter"][0].params.get("levels").cloned() else {
            panic!("{n}: {:?}", out.console)
        };
        let v = (0.5 * (levels[1] + levels[13])).clamp(0.0, 1.0);
        shown.push(v * v * (3.0 - 2.0 * v));
    }
    for (second, p) in SHOWN {
        let at = (second * 60.0).round() as usize - 1;
        assert!((shown[at] - p).abs() < 5e-4, "{second} s: {} against {p}", shown[at]);
    }
}
