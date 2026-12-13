use crate::gpu::renderer;
use image::{Rgba, RgbaImage};
use reiwand_render::{Pixels, Rehearsal, SceneAssets};
use reiwand_scene::{SCHEMA, Scene};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const W: u32 = 480;
const H: u32 = 270;
const ROWS: f32 = 16.0 * H as f32 / 1080.0;

fn rows() -> RgbaImage {
    RgbaImage::from_fn(W, H, |_, y| Rgba([(y % 256) as u8, (y / 4 % 256) as u8, 0, 255]))
}

fn repeated(scale: f32, extra: Value) -> usize {
    let r = renderer().expect("a renderer");
    let mut layer = json!({ "id": "picture", "type": "image", "image": "rows",
        "size": [W, H], "effect_plane": "layer",
        "transform": { "position": [W / 2, H / 2], "scale": [scale, scale] },
        "effects": [{ "effect": "down", "params": {} }] });
    extra.as_object().into_iter().flatten().for_each(|(k, v)| layer[k] = v.clone());
    let canvas = json!({ "size": [W, H], "background": "#b3b3b3", "parallax": { "amount": 0.0 } });
    let own = json!({ "down": { "descriptor": "fx/down.json", "wgsl": "fx/down.wgsl" } });
    let doc = json!({ "schema": SCHEMA, "canvas": canvas, "assets": { "rows": { "path": "rows.png" } },
        "layers": [layer], "effects": own });
    let mut scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap_or_else(|e| panic!("{e}"));
    let wgsl = format!(
        "@fragment fn fs_down(in: VertexOut) -> @location(0) vec4<f32> {{ return tap(from_layer(layer_uv(in.uv) + vec2<f32>(0.0, {}))); }}",
        ROWS / H as f32
    );
    let descriptor = json!({ "id": "down", "cost": {}, "params": [], "passes": [{ "entry": "fs_down", "inputs": ["previous"] }] });
    let files = move |path: &str, _: usize| {
        Ok::<_, String>(match path {
            "fx/down.json" => reiwand_fill::descriptors::completed(&descriptor.to_string()).into_bytes(),
            _ => wgsl.clone().into_bytes(),
        })
    };
    scene.adopt(&BTreeMap::new(), files).unwrap_or_else(|e| panic!("{e}"));
    let assets =
        SceneAssets { images: [("rows".to_string(), Pixels::new(rows()))].into(), ..Default::default() };
    let wanted = Rehearsal { edge: W, wall: 0.0, ..Rehearsal::default() };
    let frame = &r.rehearse(&scene, &assets, &Default::default(), &wanted).unwrap().frames[0];
    let at = |y: u32| frame.get_pixel(W / 2, y).0;
    (1..H).rev().take_while(|y| at(*y) == at(y - 1)).count()
}

#[test]
fn effects_read_the_picture_past_the_canvas_edge() {
    if renderer().is_none() {
        return;
    }
    let none = json!({});
    assert_eq!(repeated(1.0, none.clone()), ROWS as usize, "the picture really ends at the canvas edge");
    for scale in [1.04, 1.1] {
        assert_eq!(repeated(scale, none.clone()), 0, "scale {scale}");
    }
    let screen = json!({ "effect_plane": "screen" });
    assert_eq!(repeated(1.1, screen), 0, "in the plane of the screen");
}
