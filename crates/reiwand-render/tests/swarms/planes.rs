use super::drawn::{dot, seen_all};
use super::*;

const SIDE: f32 = 40.0;
const FOCAL: f32 = 40.0;
const TURNS: [[f32; 2]; 4] = [[0.0, 60.0], [60.0, 0.0], [0.0, 120.0], [30.0, -50.0]];
const CHECKED: &str = "fn particle(p: Sprite) -> Sprite {\n    return p;\n}\nfn pixel(p: Pixel) -> vec4<f32> {\n    let at = floor(p.uv * 4.0);\n    return vec4<f32>(vec3<f32>((at.x + at.y) % 2.0), 1.0);\n}\n";
const SHADED: &str = "fn particle(p: Sprite) -> Sprite {\n    var o = p;\n    o.color = vec4<f32>(p.corner.x, 0.0, 1.0, 1.0);\n    return o;\n}\nfn pixel(p: Pixel) -> vec4<f32> {\n    return p.color;\n}\n";

fn card(turn: [f32; 2], render: Value) -> Value {
    let mut s = dot([80.0, 40.0], json!({ "render": render, "perspective": { "focal": FOCAL, "near": 1 } }));
    s["init"] = json!({ "life": [30, 30], "speed": [0, 0], "size": [SIDE, SIDE], "color": ["#ffffff", "#ffffff"],
        "depth": [0, 0], "tilt": { "angle": [turn, turn], "angle_exponent": 1.0, "spin": [[0, 0], [0, 0]] } });
    s
}

fn place(uv: [f32; 2], turn: [f32; 2]) -> [f32; 2] {
    let [q, p] = uv.map(|v| (v - 0.5) * SIDE);
    let [x, y] = turn.map(f32::to_radians);
    let back = |a: f32| a.sin() * a.cos().signum();
    let w = 1.0 + (p * back(x) - q * back(y)) / FOCAL;
    [80.0 + q * y.cos().abs() / w, 40.0 + p * x.cos().abs() / w]
}

fn shaded(r: &Renderer, turn: [f32; 2], wgsl: &str, gpu: bool) -> Option<Vec<u8>> {
    let files = [
        ("effects/own.json", r#"{ "id": "own", "stage": "particle", "cost": {} }"#),
        ("effects/own.wgsl", wgsl),
    ];
    let layer = json!({ "id": "p", "type": "particles", "system": "s" });
    let systems = json!({ "s": card(turn, json!({ "shader": "own" })) });
    let (p, left) = seen_all(r, (systems, vec![layer]), (&files, "srgb"), gpu)?;
    assert!(left.is_empty(), "{left:?}");
    Some(p)
}

fn textured(r: &Renderer, turn: [f32; 2], gpu: bool) -> Option<Vec<u8>> {
    let checks = image::RgbaImage::from_fn(64, 64, |x, y| {
        let v = ((x / 16 + y / 16) % 2 * 255) as u8;
        image::Rgba([v, v, v, 255])
    });
    let layers = json!([{ "id": "s", "type": "particles", "system": "s" }]);
    let systems = json!({ "s": card(turn, json!({ "texture": "card" })) });
    let assets = json!({ "card": { "path": "card.png" } });
    let mut run = Run::with(r, (systems, layers, assets), vec![("card", Pixels::new(checks))], gpu)?;
    run.frame(r, 0.0);
    Some(run.frame(r, 1.0 / 30.0))
}

#[test]
fn the_picture_of_a_turned_sprite_follows_its_plane() {
    let Some(r) = renderer() else { return };
    for (gpu, turn) in [false, true].into_iter().flat_map(|g| TURNS.map(|t| (g, t))) {
        let Some(own) = textured(r, turn, gpu) else { return };
        let package = shaded(r, turn, CHECKED, gpu).unwrap();
        for (name, pixels) in [("plain", own), ("package", package)] {
            let wrong: Vec<_> = (0..16u32)
                .map(|k| [k % 4, k / 4])
                .filter(|[i, j]| {
                    let [x, y] = place([*i, *j].map(|v| (v as f32 + 0.5) / 4.0), turn);
                    (at(&pixels, x as u32, y as u32)[0] > 127) != ((i + j) % 2 == 1)
                })
                .collect();
            assert!(wrong.is_empty(), "gpu {gpu}, {name}, turned {turn:?}: squares out of place: {wrong:?}");
        }
    }
}

#[test]
fn the_colors_of_the_corners_of_a_turned_sprite_stay_spread_on_the_screen() {
    let Some(r) = renderer() else { return };
    let turn = [0.0, 60.0];
    let [left, right] = [0.0, 1.0].map(|u| place([u, 0.5], turn)[0]);
    for gpu in [false, true] {
        let Some(pixels) = shaded(r, turn, SHADED, gpu) else { return };
        let (from, to) = (left.ceil() as u32 + 1, right as u32 - 1);
        for x in from..to {
            let (seen, part) = (at(&pixels, x, 40), (x as f32 + 0.5 - left) / (right - left));
            let want = part * 255.0;
            assert!(
                (f32::from(seen[0]) - want).abs() < 3.0 && seen[2] > 253,
                "gpu {gpu}, {x}: {seen:?}, {want}"
            );
        }
    }
}
