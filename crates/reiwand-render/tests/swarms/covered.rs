use super::*;
use image::{Rgba, RgbaImage};

fn drop(r: &Renderer, mode: &str, opacity: u8, shift: u32) -> Option<Vec<u8>> {
    let hex = format!("#ff4040{opacity:02x}");
    let mut render = json!({ "texture": "dot", "color_over_life": [[0, hex], [1, hex]] });
    if shift > 0 {
        render["refract"] = json!({ "normal": "bump", "units": "pixels", "shift": shift, "color": mode });
    }
    let s = json!({ "capacity": 4, "seed": 2, "emitters": [{ "shape": { "point": [80, 40] }, "bursts": [{ "count": 1 }] }],
        "init": { "life": [30, 30], "speed": [0, 0], "size": [56, 56], "color": ["#ffffff", "#ffffff"] }, "render": render });
    let layers = json!([
        { "blend_space": "canvas", "id": "back", "type": "image", "filter_values": "light", "image": "checks", "size": [160, 80], "transform": { "position": [80, 40] } },
        { "blend_space": "canvas", "id": "p", "type": "particles", "system": "s" }]);
    let assets = json!({ "checks": { "path": "checks.png" }, "bump": { "path": "bump.png", "linear": true }, "dot": { "path": "dot.png" } });
    let checks = RgbaImage::from_fn(160, 80, |x, y| {
        Rgba(if (x / 3 + y / 3) % 2 == 0 { [20, 20, 160, 255] } else { [240; 4] })
    });
    let bump = RgbaImage::from_fn(32, 32, |x, y| {
        let (nx, ny) = ((x as f32 - 15.5) / 16.0, (y as f32 - 15.5) / 16.0);
        Rgba([(128.0 + nx * 127.0) as u8, (128.0 + ny * 127.0) as u8, 200, 255])
    });
    let dot = RgbaImage::from_fn(32, 32, |x, y| {
        Rgba([255, 255, 255, if (x as f32 - 15.5).hypot(y as f32 - 15.5) < 14.4 { 255 } else { 0 }])
    });
    let images =
        vec![("checks", Pixels::new(checks)), ("bump", Pixels::new(bump)), ("dot", Pixels::new(dot))];
    let mut run = Run::with(r, (json!({ "s": s }), layers, assets), images, true)?;
    Some((0..3).map(|_| run.frame(r, 1.0 / 30.0)).last().unwrap())
}

fn inside() -> impl Iterator<Item = (u32, u32)> {
    (24..56)
        .flat_map(|y| (64..96).map(move |x| (x, y)))
        .filter(|&(x, y)| (x as f32 - 80.0).hypot(y as f32 - 40.0) < 18.0)
}

#[test]
fn a_translucent_drop_shows_the_unbent_background_through_it() {
    let Some(r) = renderer() else { return };
    let Some(plain) = drop(r, "none", 0, 0) else { return };
    let Some(full) = drop(r, "none", 255, 5) else { return };
    let Some(half) = drop(r, "none", 128, 10) else { return };
    let lin = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    let mixed = |(x, y): (u32, u32)| {
        let (b, f, h) = (at(&plain, x, y), at(&full, x, y), at(&half, x, y));
        (0..3).all(|c| ((lin(b[c]) + lin(f[c])) / 2.0 - lin(h[c])).abs() <= 0.03)
    };
    let bent = inside().filter(|&(x, y)| at(&plain, x, y) != at(&full, x, y)).collect::<Vec<_>>();
    assert!(bent.len() > 100, "the drop does not bend: {}", bent.len());
    let off = bent.iter().filter(|&&p| !mixed(p)).count();
    assert!(
        off * 20 <= bent.len(),
        "at opacity 0.5 half of the unbent background shows: {off} of {} pixels off",
        bent.len()
    );
}
