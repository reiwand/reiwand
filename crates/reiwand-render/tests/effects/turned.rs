use super::*;

const LINES: [u32; 6] = [9, 40, 64, 65, 100, 122];
const TURN: f32 = 2.0;

fn turned(plane: &str) -> Option<Shot> {
    let (tw, th) = (2 * W + 2, 2 * H + 1);
    let input = RgbaImage::from_fn(tw, th, |x, _| Rgba(if LINES.contains(&x) { [255; 4] } else { [0, 0, 0, 255] }));
    let copy = "@fragment fn fs_once(in: VertexOut) -> @location(0) vec4<f32> { return tap(in.uv); }";
    let json = json!({ "id": "once", "cost": {}, "params": [], "passes": [{ "entry": "fs_once" }] });
    let turn = json!({ "position": [W / 2, H / 2], "rotation": TURN });
    let src = json!({ "effect_density": "picture", "effect_plane": plane, "transform": turn });
    Fx::new("once", json!({})).own(json, copy).input(input).space("srgb").src(src).shot()
}

fn law(x: u32, y: u32) -> f32 {
    let (s, c) = TURN.to_radians().sin_cos();
    let (dx, dy) = (x as f32 + 0.5 - W as f32 / 2.0, y as f32 + 0.5 - H as f32 / 2.0);
    let u = c * dx + s * dy + W as f32 / 2.0;
    let t = u * (2 * W + 2) as f32 / W as f32 - 0.5;
    LINES.iter().map(|&l| 255.0 * (1.0 - (t - l as f32).abs()).max(0.0)).sum()
}

fn most(shot: &Shot) -> f32 {
    let inner = (4..H - 4).flat_map(|y| (4..W - 4).map(move |x| (x, y)));
    inner.map(|(x, y)| (f32::from(shot.0.get_pixel(x, y).0[0]) - law(x, y)).abs()).fold(0.0, f32::max)
}

#[test]
fn a_turned_picture_with_its_effects_in_its_own_plane_is_sampled_once_per_screen_pixel() {
    let (Some(layer), Some(screen)) = (turned("layer"), turned("screen")) else { return };
    let (own, before) = (most(&layer), most(&screen));
    assert!(own <= 2.0, "layer: {own} away from one sample of the turned picture");
    assert!(before > 8.0, "screen: {before} away, it should still draw as before");
}
