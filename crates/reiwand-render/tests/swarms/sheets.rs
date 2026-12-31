use super::drawn::dot;
use super::*;
use image::{Rgba, RgbaImage};

fn played(r: &Renderer, cycles: Value, mix: bool, seconds: &[f64]) -> Option<Vec<[u8; 3]>> {
    let render = json!({ "texture": "sheet", "frames": "life", "mix": mix, "cycles": cycles });
    let system = dot(
        [80.0, 40.0],
        json!({ "init": { "life": [4, 4], "speed": [0, 0], "size": [24, 24],
        "color": ["#ffffff", "#ffffff"] }, "render": render }),
    );
    let layers = json!([{ "id": "p", "type": "particles", "system": "s" }]);
    let assets = json!({ "sheet": { "path": "sheet.png", "atlas": [1, 4] } });
    let cells = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 0, 255]];
    let sheet = RgbaImage::from_fn(64, 16, |x, _| Rgba(cells[(x / 16) as usize]));
    let mut run =
        Run::with(r, (json!({ "s": system }), layers, assets), vec![("sheet", Pixels::new(sheet))], true)?;
    run.frame(r, 0.0);
    let (mut now, mut out) = (0.0, Vec::new());
    for at_time in seconds {
        let mut pixels = Vec::new();
        while now < at_time - 1e-6 {
            pixels = run.frame(r, 1.0 / 30.0);
            now += 1.0 / 30.0;
        }
        out.push(at(&pixels, 80, 40));
    }
    Some(out)
}

#[test]
fn a_sheet_played_over_the_life_ends_on_its_last_frame_when_frames_mix() {
    let Some(r) = renderer() else { return };
    let Some(once) = played(r, json!(null), true, &[2.5, 3.25, 3.5, 3.9]) else { return };
    assert!(once[0][2] > 100 && once[0][0] > 100, "the third frame still blends into the fourth: {once:?}");
    for c in &once[1..] {
        assert!(c[0] > 250 && c[1] > 250 && c[2] < 5, "the last frame stays as it is: {once:?}");
    }
    let Some(plain) = played(r, json!(null), false, &[3.5]) else { return };
    assert_eq!(plain[0], once[2], "as without mix");
    let Some(twice) = played(r, json!(2), true, &[1.75, 3.75, 3.9]) else { return };
    assert!(
        twice[0][0] > 250 && (150..230).contains(&twice[0][1]),
        "between two passes the last frame blends into the first: {twice:?}"
    );
    for c in &twice[1..] {
        assert!(c[0] > 250 && c[1] > 250 && c[2] < 5, "the last pass ends on the last frame: {twice:?}");
    }
}
