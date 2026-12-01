use super::kit::{SIDE, mesh, pixels, renderer, rgb, sketch};
use image::{Rgba, RgbaImage};
use reiwand_render::{Pixels, SceneAssets};
use reiwand_scene::{Quality, Runtime, SCHEMA, Scene, Values};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

const SCALE: f32 = 1.5;

fn alpha(i: i32) -> f32 {
    f32::from(u8::from((16..40).contains(&i.clamp(0, SIDE as i32 - 1))))
}

fn picture() -> RgbaImage {
    RgbaImage::from_fn(SIDE, SIDE, |x, _| match x {
        16..40 => Rgba([0, 0, 0, 255]),
        ..48 => Rgba([255, 255, 255, 0]),
        _ => Rgba([0, 0, 0, 0]),
    })
}

fn expected(x: u32, dx: f32) -> u8 {
    let lerp = |f: f32, a: f32, b: f32| a + (b - a) * f;
    let sheet = |i: i32| {
        let s = i as f32 + dx;
        lerp(s - s.floor(), alpha(s.floor() as i32), alpha(s.floor() as i32 + 1))
    };
    let s = (x as f32 + 0.5 - SIDE as f32 / 2.0) / SCALE + SIDE as f32 / 2.0 - 0.5;
    let j = s.floor() as i32;
    (lerp(s - s.floor(), sheet(j), sheet(j + 1)) * 255.0).round() as u8
}

fn drawn(dx: f32, output: &str, written: &str) -> Vec<u8> {
    let r = renderer().expect("a renderer");
    let effects = json!([{ "effect": "shift", "over": "sheet", "params": {} }]);
    let place = json!({ "position": [SIDE / 2, SIDE / 2], "scale": [SCALE, SCALE] });
    let layer = mesh(json!({ "effects": effects, "effect_density": "screen", "transform": place,
        "effect_output": output, "posing": "pixels", "filter_values": "stored", "alpha_mix": "canvas" }));
    let own = json!({ "shift": { "descriptor": "fx/shift.json", "wgsl": "fx/shift.wgsl" } });
    let assets = json!({ "pic": { "path": "pic.png" }, "mesh": { "path": "mesh.glb" } });
    let canvas = json!({ "size": [SIDE, SIDE], "background": "#000000", "blend_space": "srgb" });
    let doc =
        json!({ "schema": SCHEMA, "canvas": canvas, "assets": assets, "layers": [layer], "effects": own });
    let mut scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap_or_else(|e| panic!("{e}"));
    let glb = sketch(false);
    let wgsl = format!(
        "@fragment fn fs_shift(in: VertexOut) -> @location(0) vec4<f32> {{
            let a = tap(from_layer(layer_uv(in.uv) + vec2<f32>({dx} / {SIDE}.0, 0.0))).a;
            return {written};
        }}"
    );
    let descriptor: Value = json!({ "id": "shift", "cost": {}, "params": [], "passes": [{ "entry": "fs_shift", "inputs": ["previous"] }] });
    let files = move |path: &str, _: usize| {
        Ok::<_, String>(match path {
            "fx/shift.json" => reiwand_fill::descriptors::completed(&descriptor.to_string()).into_bytes(),
            "fx/shift.wgsl" => wgsl.as_bytes().to_vec(),
            _ => glb.clone(),
        })
    };
    scene.adopt(&BTreeMap::new(), files).unwrap_or_else(|e| panic!("{e}"));
    let images = [("pic".to_string(), Pixels::new(picture()))].into();
    let mut view =
        r.scene_view(&scene, &SceneAssets { images, ..Default::default() }, &Values::new()).unwrap();
    let runtime = Runtime::new(Arc::new(scene), Values::new());
    let frame = runtime.frame(view.view((SIDE, SIDE)), Quality::Q3);
    let image = r.render_scene(&mut view, &runtime, &frame, (SIDE, SIDE), Quality::Q3, &[]).unwrap();
    pixels(r, image)
}

fn worst(px: &[u8], dx: f32) -> u8 {
    (0..SIDE).map(|x| rgb(px, x, SIDE / 2)[0].abs_diff(expected(x, dx))).max().unwrap_or(0)
}

#[test]
fn a_straight_sheet_effect_keeps_the_colour_it_writes_under_alpha_zero() {
    if renderer().is_none() {
        return;
    }
    for dx in [0.5, 1.5, -1.5, 2.3] {
        let straight = drawn(dx, "straight", "vec4<f32>(1.0, 1.0, 1.0, a)");
        assert!(worst(&straight, dx) <= 1, "shift {dx}: straight colour under alpha 0 reaches the mesh");
    }
    let multiplied = drawn(1.5, "premultiplied", "vec4<f32>(a, a, a, a)");
    assert!(worst(&multiplied, 1.5) > 8, "a premultiplied effect writes no colour under alpha 0");
}
