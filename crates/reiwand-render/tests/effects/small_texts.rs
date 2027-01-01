use super::*;

const FONT: &[u8] = include_bytes!("../../../../apps/reiwand-app/look/fonts/Onest.ttf");
const SOFT: &str = "@fragment fn fs_soft(in: VertexOut) -> @location(0) vec4<f32> {
    let s = fx.texel.xy;
    let wide = abs(vec2<f32>(textureDimensions(input_tex)) * s - 1.0);
    let sides = tap(in.uv + vec2<f32>(s.x, 0.0)) + tap(in.uv - vec2<f32>(s.x, 0.0));
    let ends = tap(in.uv + vec2<f32>(0.0, s.y)) + tap(in.uv - vec2<f32>(0.0, s.y));
    return select((tap(in.uv) + sides + ends) / 5.0, vec4<f32>(1.0), any(wide > vec2<f32>(0.01)));
}";

struct Case {
    scale: [f32; 2],
    more: Value,
    quality: Quality,
    screen: (u32, u32),
}

fn drawn(case: &Case) -> Option<RgbaImage> {
    let soft = json!({ "id": "soft", "cost": {}, "params": [],
        "passes": [{ "entry": "fs_soft" }, { "entry": "fs_soft" }] });
    let mut text = json!({ "id": "t", "type": "text", "text": "12:34", "font": "f", "size": 40, "padding": 8,
        "color": "#ffffff", "hinting": "auto", "effect_plane": "layer",
        "effects": [{ "effect": "soft" }, { "effect": "soft" }],
        "transform": { "position": [32, 16], "scale": case.scale } });
    case.more.as_object().into_iter().flatten().for_each(|(k, v)| text[k] = v.clone());
    let base = json!({ "id": "base", "type": "solid", "color": "#ff0000", "size": [1, 1],
        "opacity": 0, "transform": { "position": [32, 16] } });
    let mut fx = Fx::chain(json!([])).input(solid([120; 3])).space("srgb").quality(case.quality);
    fx = fx.own(soft, SOFT).layer(base).layer(text);
    fx.assets.insert("f".into(), json!({ "path": "f.ttf" }));
    fx.files.fonts.insert("f".into(), Arc::new(FONT.to_vec()));
    Some(fx.run()?.shot_at(case.screen).0)
}

fn read_once(whole: &RgbaImage, [kx, ky]: [f32; 2], (w, h): (u32, u32)) -> RgbaImage {
    let level = |x: f32, y: f32, c: usize| {
        let side = |v: f32, n: u32| v.clamp(0.0, n as f32 - 1.0) as u32;
        f32::from(whole.get_pixel(side(x, whole.width()), side(y, whole.height())).0[c])
    };
    RgbaImage::from_fn(w, h, |x, y| {
        let at = |v: u32, n: u32, k: f32, all: u32| {
            (v as f32 + 0.5 - n as f32 / 2.0) * k + all as f32 / 2.0 - 0.5
        };
        let (u, v) = (at(x, w, kx, whole.width()), at(y, h, ky, whole.height()));
        let (i, j) = (u.floor(), v.floor());
        let (f, g) = (u - i, v - j);
        let mixed = |c: usize| {
            let top = level(i, j, c) * (1.0 - f) + level(i + 1.0, j, c) * f;
            let low = level(i, j + 1.0, c) * (1.0 - f) + level(i + 1.0, j + 1.0, c) * f;
            (top * (1.0 - g) + low * g).round() as u8
        };
        Rgba([mixed(0), mixed(1), mixed(2), 255])
    })
}

fn apart(a: &RgbaImage, b: &RgbaImage) -> (u8, f32) {
    let off = a.iter().zip(b.iter()).map(|(a, b)| a.abs_diff(*b));
    let (most, sum) = off.fold((0, 0.0), |(m, s), d| (d.max(m), s + f32::from(d)));
    (most, sum / (a.width() * a.height() * 3) as f32)
}

#[test]
fn a_hinted_text_runs_its_effects_on_its_own_pixels_however_much_the_screen_shrinks_it() {
    let eighth = [0.125; 2];
    let q3 = Quality::Q3;
    let whole = Case { scale: eighth, more: json!({}), quality: q3, screen: (512, 256) };
    let Some(whole) = drawn(&whole) else { return };
    assert!(whole.pixels().any(|p| p.0[0] > 240), "nothing drawn");
    let child = json!({ "parent": "base", "transform": { "position": [0, 0], "scale": eighth } });
    let plane = json!({ "effect_plane": "screen" });
    for (scale, more, screen) in [
        (eighth, json!({}), (256, 128)),
        (eighth, json!({}), (200, 100)),
        (eighth, child.clone(), (128, 64)),
        (eighth, plane, (64, 32)),
        (eighth, child, (40, 20)),
        ([0.05, 0.0375], json!({}), (256, 128)),
        ([0.03, 0.1], json!({}), (256, 128)),
    ] {
        let Some(found) = drawn(&Case { scale, more: more.clone(), quality: q3, screen }) else { return };
        let k = scale.map(|s| 512.0 * 0.125 / (screen.0 as f32 * s));
        let (most, mean) = apart(&found, &read_once(&whole, k, screen));
        assert!(most <= 12 && mean < 0.05, "shrunk {k:?} with {more}: differs by {most}, {mean} on average");
    }
}

#[test]
fn a_hinted_text_shrunk_far_keeps_its_letters_at_the_lower_levels_and_when_turned() {
    let screen = (64, 32);
    let case = |more: Value, quality: Quality| Case { scale: [0.125; 2], more, quality, screen };
    let Some(whole) = drawn(&Case { screen: (512, 256), ..case(json!({}), Quality::Q3) }) else { return };
    let want = read_once(&whole, [8.0; 2], screen);
    for (quality, limit) in [(Quality::Q2, 0.6), (Quality::Q1, 0.6), (Quality::Q0, 0.6)] {
        let Some(found) = drawn(&case(json!({}), quality)) else { return };
        let (_, mean) = apart(&found, &want);
        assert!(mean < limit, "{quality:?}: {mean} on average");
    }
    let turned = |degrees: f32| {
        drawn(&case(json!({ "transform": { "position": [32, 16], "scale": [0.125, 0.125], "rotation": degrees } }), Quality::Q3))
    };
    let (Some(half), Some(none)) = (turned(180.0), turned(0.0)) else { return };
    let (_, mean) = apart(&image::imageops::rotate180(&half), &none);
    assert!(mean < 0.6, "turned by half: {mean} on average");
}
