use crate::gpu::renderer;
use image::{Rgba, RgbaImage};
use reiwand_render::{Pixels, Rehearsal, SceneAssets};
use reiwand_scene::{SCHEMA, Scene};
use serde_json::json;
use std::collections::BTreeMap;

const W: u32 = 640;
const H: u32 = 360;
const SIZE: [u32; 2] = [300, 200];
const SCALE: f32 = 1.7;

fn detail() -> RgbaImage {
    let mut seed = 5u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 24) as u8
    };
    let blocks: Vec<[u8; 3]> = (0..SIZE[0] / 2 * SIZE[1] / 2).map(|_| [next(), next(), next()]).collect();
    RgbaImage::from_fn(SIZE[0], SIZE[1], |x, y| {
        let [r, g, b] = blocks[(y / 2 * (SIZE[0] / 2) + x / 2) as usize];
        Rgba([r, g, b, 255])
    })
}

const ONE: [f32; 4] = [0.004, 25.0, 0.006, 20.0];
const TWO: [f32; 4] = [0.005, 15.0, 0.004, 30.0];

fn moved(a: [f32; 4], u: [f32; 2]) -> [f32; 2] {
    [u[0] + a[0] * (a[1] * u[1] + 1.0).sin(), u[1] + a[2] * (a[3] * u[0] + 2.0).sin()]
}

fn read(from: &RgbaImage, u: [f32; 2]) -> [f32; 3] {
    let at = |v: f32, n: u32| (v * n as f32 - 0.5).clamp(0.0, n as f32 - 1.0);
    let (x, y) = (at(u[0], SIZE[0]), at(u[1], SIZE[1]));
    let (x0, y0) = (x.floor() as u32, y.floor() as u32);
    let (x1, y1) = ((x0 + 1).min(SIZE[0] - 1), (y0 + 1).min(SIZE[1] - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    std::array::from_fn(|k| {
        let p = |x: u32, y: u32| f32::from(from.get_pixel(x, y).0[k]);
        (p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx) * (1.0 - fy)
            + (p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx) * fy
    })
}

fn modelled(plane: &str, rotation: f32) -> f32 {
    let (drawn, picture) = (drawn(plane, rotation), detail());
    let first = RgbaImage::from_fn(SIZE[0], SIZE[1], |x, y| {
        let u = [(x as f32 + 0.5) / SIZE[0] as f32, (y as f32 + 0.5) / SIZE[1] as f32];
        let [r, g, b] = read(&picture, moved(ONE, u)).map(|v| v.round() as u8);
        Rgba([r, g, b, 255])
    });
    let (sin, cos) = rotation.to_radians().sin_cos();
    let (mut seen, mut far) = (0u32, 0u32);
    for y in 0..H {
        for x in 0..W {
            let d = [x as f32 + 0.5 - W as f32 / 2.0, y as f32 + 0.5 - H as f32 / 2.0];
            let local = [(cos * d[0] + sin * d[1]) / SCALE, (cos * d[1] - sin * d[0]) / SCALE];
            let u = [local[0] / SIZE[0] as f32 + 0.5, local[1] / SIZE[1] as f32 + 0.5];
            if local[0].abs() > SIZE[0] as f32 / 2.0 - 6.0 || local[1].abs() > SIZE[1] as f32 / 2.0 - 6.0 {
                continue;
            }
            let (want, got) = (read(&first, moved(TWO, u)), drawn.get_pixel(x, y).0);
            seen += 1;
            far += u32::from((0..3).any(|k| (want[k] - f32::from(got[k])).abs() >= 3.0));
        }
    }
    assert!(seen > 50_000, "{seen} pixels compared");
    far as f32 / seen as f32
}

fn wave(a: [f32; 4]) -> String {
    format!(
        "@fragment fn fs_wave(in: VertexOut) -> @location(0) vec4<f32> {{ let u = layer_uv(in.uv); \
         return tap(from_layer(u + vec2<f32>({} * sin({} * u.y + 1.0), {} * sin({} * u.x + 2.0)))); }}",
        a[0], a[1], a[2], a[3]
    )
}

fn drawn(plane: &str, rotation: f32) -> RgbaImage {
    let r = renderer().expect("a renderer");
    let effect = |id: &str| json!({ "effect": id, "params": {} });
    let layer = json!({ "id": "picture", "type": "image", "image": "detail", "size": SIZE,
        "effect_plane": plane, "effects": [effect("one"), effect("two")],
        "transform": { "position": [W / 2, H / 2], "scale": [SCALE, SCALE], "rotation": rotation } });
    let canvas = json!({ "size": [W, H], "background": "#3c3c3c", "blend_space": "srgb", "parallax": { "amount": 0.0 } });
    let file = |id: &str| json!({ "descriptor": format!("fx/{id}.json"), "wgsl": format!("fx/{id}.wgsl") });
    let doc = json!({ "schema": SCHEMA, "canvas": canvas, "assets": { "detail": { "path": "detail.png" } },
        "layers": [layer], "effects": { "one": file("one"), "two": file("two") } });
    let mut scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap_or_else(|e| panic!("{e}"));
    let files = |path: &str, _: usize| {
        let id = &path[3..6];
        let pass = json!({ "entry": "fs_wave", "inputs": ["previous"] });
        let descriptor = json!({ "id": id, "cost": {}, "params": [], "passes": [pass] });
        Ok::<_, String>(match (path.ends_with("json"), id) {
            (true, _) => reiwand_fill::descriptors::completed(&descriptor.to_string()).into_bytes(),
            (false, "one") => wave(ONE).into_bytes(),
            _ => wave(TWO).into_bytes(),
        })
    };
    scene.adopt(&BTreeMap::new(), files).unwrap_or_else(|e| panic!("{e}"));
    let assets =
        SceneAssets { images: [("detail".to_string(), Pixels::new(detail()))].into(), ..Default::default() };
    let wanted = Rehearsal { edge: W, wall: 0.0, ..Rehearsal::default() };
    r.rehearse(&scene, &assets, &Default::default(), &wanted).unwrap().frames[0].clone()
}

fn apart(plane: &str) -> f32 {
    let (upright, turned) = (drawn(plane, 0.0), drawn(plane, 90.0));
    let half = [SIZE[0] as f32 * SCALE / 2.0 - 8.0, SIZE[1] as f32 * SCALE / 2.0 - 8.0];
    let (mut seen, mut far) = (0u32, 0u32);
    for y in 0..H {
        for x in 0..W {
            let (tx, ty) =
                ((W / 2 + H / 2 - 1) as i64 - i64::from(y), i64::from(x + H / 2) - i64::from(W / 2));
            let inside = (x as f32 + 0.5 - W as f32 / 2.0).abs() < half[0]
                && (y as f32 + 0.5 - H as f32 / 2.0).abs() < half[1];
            if !inside || !(0..i64::from(W)).contains(&tx) || !(0..i64::from(H)).contains(&ty) {
                continue;
            }
            let (a, b) = (upright.get_pixel(x, y).0, turned.get_pixel(tx as u32, ty as u32).0);
            seen += 1;
            far += u32::from((0..3).any(|k| a[k].abs_diff(b[k]) >= 3));
        }
    }
    assert!(seen > 50_000, "{seen} pixels compared");
    far as f32 / seen as f32
}

#[test]
fn the_sharp_plane_draws_a_turned_picture_as_an_upright_one() {
    if renderer().is_none() {
        return;
    }
    let soft = apart("layer");
    assert!(soft > 0.5, "in the layer's plane the turned picture is softer: {soft}");
    let sharp = apart("layer_sharp");
    assert!(sharp == 0.0, "the turned picture is the upright one: {sharp}");
}

#[test]
fn the_sharp_plane_draws_its_last_pass_once_per_pixel_of_the_screen_through_the_turn() {
    if renderer().is_none() {
        return;
    }
    let upright = modelled("layer_sharp", 0.0);
    assert!(upright == 0.0, "an upright picture: {upright}");
    let soft = modelled("layer", 20.0);
    assert!(soft > 0.5, "in the layer's plane the turn reads the result once more: {soft}");
    let sharp = modelled("layer_sharp", 20.0);
    assert!(sharp == 0.0, "turned 20 degrees: {sharp}");
}
