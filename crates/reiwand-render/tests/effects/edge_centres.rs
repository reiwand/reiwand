use super::*;

const ONE: [u8; 4] = [200, 120, 40, 255];
const BELOW: &str = "#305070";

fn stored() -> (Value, &'static str) {
    let json = json!({ "id": "stored", "cost": {}, "params": [{ "id": "picture", "type": "texture", "prefill": "" }],
        "passes": [{ "entry": "fs_stored", "inputs": ["previous", "asset:picture"] }] });
    let wgsl = "@fragment fn fs_stored(in: VertexOut) -> @location(0) vec4<f32> { return asset_at(aux0, in.uv); }";
    (json, wgsl)
}

fn same() -> (Value, &'static str) {
    let json = json!({ "id": "same", "cost": {}, "params": [], "passes": [{ "entry": "fs_same" }] });
    (json, "@fragment fn fs_same(in: VertexOut) -> @location(0) vec4<f32> { return tap(in.uv); }")
}

fn chains() -> [(&'static str, Value); 5] {
    let neutral = json!({ "exposure": 0, "contrast": 1, "saturation": 1, "hue": 0 });
    let built = json!({ "effect": "color_adjust", "params": neutral });
    let (same, stored) = (json!({ "effect": "same" }), json!({ "effect": "stored", "params": { "picture": "src" } }));
    [
        ("same", json!([same])),
        ("built in", json!([built])),
        ("stored", json!([stored])),
        ("stored and same", json!([stored, same])),
        ("stored, built in and same", json!([stored, built, same])),
    ]
}

struct Case<'a> {
    input: &'a RgbaImage,
    at: [f32; 2],
    nearest: bool,
    plane: &'a str,
    quality: Quality,
    screen: (u32, u32),
}

fn drawn(case: &Case<'_>, chain: Value) -> Option<RgbaImage> {
    let mut src = json!({ "size": [40, 20], "transform": { "position": case.at } });
    let linear = chain.to_string().contains("stored");
    if chain.as_array().is_some_and(|c| !c.is_empty()) {
        src["effect_plane"] = json!(case.plane);
    }
    let ((a, b), (c, d)) = (stored(), same());
    let fx = Fx::chain(chain).input(case.input.clone()).src(src).background(BELOW).space("srgb");
    let mut fx = fx.own(a, b).own(c, d).quality(case.quality);
    let filter = if case.nearest { "nearest" } else { "linear" };
    fx.assets.insert("src".into(), json!({ "path": "src.png", "linear": linear, "filter": filter }));
    Some(fx.run()?.shot_at(case.screen).0)
}

fn agree(case: &Case<'_>, within: u8) -> bool {
    let Some(plain) = drawn(case, json!([])) else { return false };
    for (name, chain) in chains() {
        let Some(found) = drawn(case, chain) else { return false };
        let off = |(x, y, p): (u32, u32, &Rgba<u8>)| {
            let want = plain.get_pixel(x, y);
            let far = p.0.iter().zip(want.0).any(|(a, b)| a.abs_diff(b) > within);
            far.then(|| format!("{x},{y} is {:?}, not {:?}", p.0, want.0))
        };
        let wrong: Vec<String> = found.enumerate_pixels().filter_map(off).collect();
        let (at, screen, near, plane, q) = (case.at, case.screen, case.nearest, case.plane, case.quality);
        assert!(
            wrong.is_empty(),
            "{name} at {at:?} on {screen:?}, nearest {near}, {plane}, {q:?}: {} pixels, {:?}",
            wrong.len(),
            wrong.first()
        );
    }
    true
}

fn of_one_colour(w: u32, h: u32) -> RgbaImage {
    RgbaImage::from_pixel(w, h, Rgba(ONE))
}

#[test]
fn a_picture_with_effects_ends_at_the_pixels_whose_centres_it_covers_at_every_size_and_level() {
    let input = of_one_colour(240, 120);
    let screens = [(64, 32), (80, 40), (128, 64), (180, 90), (200, 100), (384, 192), (500, 250)];
    let places = [[32.0, 16.0], [31.63, 15.78], [32.27, 16.31], [32.08, 15.93]];
    for quality in [Quality::Q3, Quality::Q2, Quality::Q1, Quality::Q0] {
        for (n, screen) in screens.into_iter().enumerate() {
            let case = Case { input: &input, at: places[(n + quality as usize) % 4], nearest: n % 2 == 1, plane: "layer", quality, screen };
            if !agree(&case, 2) {
                return;
            }
        }
    }
}

#[test]
fn a_picture_with_effects_ends_at_the_same_pixels_wherever_its_edge_falls_inside_one() {
    let input = of_one_colour(160, 80);
    for k in 0..16 {
        let at = [32.0 + k as f32 / 16.0, 16.0 - k as f32 / 16.0];
        let plane = ["screen", "layer", "layer_sharp"][k % 3];
        let case = Case { input: &input, at, nearest: false, plane, quality: Quality::Q3, screen: (64, 32) };
        if !agree(&case, 1) || !agree(&Case { nearest: true, ..case }, 1) {
            return;
        }
    }
}

#[test]
fn a_shrunk_picture_with_an_effect_that_returns_its_input_is_the_picture_up_to_its_edge() {
    let input = RgbaImage::from_fn(80, 40, |x, y| Rgba([90 + x as u8, 90 + 2 * y as u8, 180 - (x + y) as u8, 255]));
    for (at, screen) in [([31.72, 15.72], (64, 32)), ([32.4, 16.4], (100, 50)), ([31.9, 16.2], (128, 64))] {
        let case = Case { input: &input, at, nearest: false, plane: "layer", quality: Quality::Q3, screen };
        if !agree(&case, 3) {
            return;
        }
    }
}
