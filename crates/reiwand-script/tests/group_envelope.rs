use reiwand_scene::{AudioFrame, BANDS, Param, Scene};
use reiwand_script::{Frame, Limits, Script, Setup};
use serde_json::json;
use std::path::Path;

const SHOWN: [(f64, f32); 14] = [
    (0.25, 0.4974),
    (0.5, 0.5),
    (0.75, 0.5),
    (1.0, 0.5),
    (1.25, 0.0535),
    (1.5, 0.0697),
    (1.75, 0.0969),
    (2.0, 0.1434),
    (2.25, 0.2329),
    (2.5, 0.4353),
    (2.75, 0.4998),
    (3.0, 0.5),
    (3.25, 0.5),
    (3.5, 0.5),
];

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn played(frames: usize, band: impl Fn(usize) -> [f32; BANDS], long: usize) -> Vec<Vec<f32>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/authoring/examples/group-envelope");
    let mut scene = Scene::from_json(&read(&folder.join("scene.json"))).unwrap();
    scene.read_files(|path: &str, _: usize| std::fs::read(folder.join(path))).unwrap();
    let source = read(&folder.join("scripts/groups.js"));
    let setup = Setup::new(&scene, &[("scripts/groups.js".into(), source)], 7, ("en", &json!({})));
    let mut script = Script::load(&setup, Limits::default()).unwrap();
    let audio = AudioFrame { silent: false, ..AudioFrame::default() };
    let mut t = 0.0;
    (0..frames)
        .map(|n| {
            let dt = if n == long { 0.5 } else { 1.0 / 60.0 };
            t += dt;
            let heard = [band(n), band(n)];
            let frame = Frame { dt: dt as _, audio: Some(&audio), heard: &heard, ..Frame::at(t) };
            let out = script.update(&frame).unwrap();
            match out.effects["meter"][0].params.get("levels").cloned() {
                Some(Param::Table(levels)) => levels,
                _ => panic!("{n}: {:?}", out.console),
            }
        })
        .collect()
}

#[test]
fn the_group_envelope_example_gives_its_law_frame_by_frame() {
    let tone = |n: usize| {
        let mut band = [0.0f32; BANDS];
        match n {
            0 => {}
            1..=60 => band[1] = 1.0,
            _ => band[5] = 0.25,
        }
        band
    };
    let shown: Vec<f32> = played(211, tone, usize::MAX)
        .iter()
        .map(|levels| {
            let v = (0.5 * (levels[1] + levels[5])).clamp(0.0, 1.0);
            v * v * (3.0 - 2.0 * v)
        })
        .collect();
    for (second, p) in SHOWN {
        let at = (second * 60.0).round() as usize - 1;
        assert!((shown[at] - p).abs() < 5e-4, "{second} s: {} against {p}", shown[at]);
    }
}

#[test]
fn the_envelope_rearms_after_a_long_silence_and_a_long_frame_counts_as_a_quarter_second() {
    let tone = |n: usize| {
        let mut band = [0.0f32; BANDS];
        if !(60..240).contains(&n) {
            band[13] = 0.25;
        }
        band
    };
    let levels = played(260, tone, 255);
    for (at, want) in [(59, 0.4769), (150, 0.0), (240, 0.4012), (241, 0.3515), (255, 0.3297), (256, 0.3309)] {
        for side in [13, 77] {
            assert!(
                (levels[at][side] - want).abs() < 5e-4,
                "{at}/{side}: {} against {want}",
                levels[at][side]
            );
        }
    }
}
