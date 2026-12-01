use super::*;

const FAR: u32 = 7;

fn spread(density: &str) -> Option<(u8, u8)> {
    let input =
        RgbaImage::from_fn(W * FAR, H * FAR, |x, _| Rgba(if x % 2 == 0 { [0, 0, 0, 255] } else { [255; 4] }));
    let copy = "@fragment fn fs_once(in: VertexOut) -> @location(0) vec4<f32> { return tap(in.uv); }";
    let json = json!({ "id": "once", "cost": {}, "params": [], "passes": [{ "entry": "fs_once" }] });
    let src = json!({ "effect_density": density });
    let shot = Fx::new("once", json!({})).own(json, copy).input(input).space("srgb").src(src).shot()?;
    let row = (W / 4..W * 3 / 4).map(|x| shot.0.get_pixel(x, H / 2).0[0]);
    Some(row.fold((u8::MAX, 0), |(low, high), v| (low.min(v), high.max(v))))
}

#[test]
fn a_picture_the_screen_shrinks_far_runs_its_effects_as_on_the_screen_without_moire() {
    let (Some(picture), Some(screen)) = (spread("picture"), spread("screen")) else { return };
    assert!(screen.1 - screen.0 <= 8, "screen, shrunk {FAR} times: from {} to {}", screen.0, screen.1);
    assert_eq!(picture, screen, "picture, shrunk {FAR} times, against screen");
}
