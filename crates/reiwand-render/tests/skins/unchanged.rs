use super::kit::{SIDE, mesh, pixels, renderer, sketch};
use image::{Rgba, RgbaImage};
use reiwand_render::{Pixels, SceneAssets};
use reiwand_scene::{Quality, Runtime, SCHEMA, Scene, Values};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

fn hidden_white() -> RgbaImage {
    RgbaImage::from_fn(SIDE, SIDE, |x, y| match x {
        ..20 => Rgba([255, 255, 255, 0]),
        28..44 => Rgba([(x * 5) as u8, (y * 4) as u8, 200, ((x - 28) * 16 + y % 7) as u8]),
        _ => Rgba([0, 0, 0, 255]),
    })
}

fn drawn(effect: bool, space: &str) -> Vec<u8> {
    let r = renderer().expect("a renderer");
    let out = SIDE * 2;
    let effects =
        if effect { json!([{ "effect": "same", "over": "sheet", "params": {} }]) } else { json!([]) };
    let place = json!({ "position": [out / 2, out / 2], "scale": [1.37, 1.37] });
    let layer = mesh(json!({ "effects": effects, "effect_density": "screen", "transform": place,
        "posing": "pixels", "filter_values": "stored", "alpha_mix": "canvas" }));
    let own = json!({ "same": { "descriptor": "fx/same.json", "wgsl": "fx/same.wgsl" } });
    let assets = json!({ "pic": { "path": "pic.png" }, "mesh": { "path": "mesh.glb" } });
    let canvas = json!({ "size": [out, out], "background": "#000000", "blend_space": space });
    let doc =
        json!({ "schema": SCHEMA, "canvas": canvas, "assets": assets, "layers": [layer], "effects": own });
    let mut scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap_or_else(|e| panic!("{e}"));
    let glb = sketch(false);
    let wgsl = "@fragment fn fs_same(in: VertexOut) -> @location(0) vec4<f32> { return tap(from_layer(layer_uv(in.uv))); }";
    let descriptor: Value = json!({ "id": "same", "cost": {}, "params": [], "passes": [{ "entry": "fs_same", "inputs": ["previous"] }] });
    let files = move |path: &str, _: usize| {
        Ok::<_, String>(match path {
            "fx/same.json" => reiwand_fill::descriptors::completed(&descriptor.to_string()).into_bytes(),
            "fx/same.wgsl" => wgsl.as_bytes().to_vec(),
            _ => glb.clone(),
        })
    };
    scene.adopt(&BTreeMap::new(), files).unwrap_or_else(|e| panic!("{e}"));
    let images = [("pic".to_string(), Pixels::new(hidden_white()))].into();
    let mut view =
        r.scene_view(&scene, &SceneAssets { images, ..Default::default() }, &Values::new()).unwrap();
    let runtime = Runtime::new(Arc::new(scene), Values::new());
    let frame = runtime.frame(view.view((out, out)), Quality::Q3);
    let image = r.render_scene(&mut view, &runtime, &frame, (out, out), Quality::Q3, &[]).unwrap();
    pixels(r, image)
}

#[test]
fn an_effect_over_the_sheet_that_returns_its_input_keeps_the_colour_stored_under_alpha_zero() {
    if renderer().is_none() {
        return;
    }
    for space in ["srgb", "linear"] {
        let (copied, plain) = (drawn(true, space), drawn(false, space));
        let hidden = plain.chunks(4).filter(|p| p[0] > 0 && p[0] == p[1] && p[1] == p[2]).count();
        assert!(hidden > 0, "the white under alpha 0 shows at the edge on {space}");
        let off = copied.chunks(4).zip(plain.chunks(4)).filter(|(a, b)| a != b).count();
        assert_eq!(off, 0, "the copy draws as no effect on {space}");
    }
}
