use super::kit::{SIDE, near, pixels, renderer, rgb, sketch};
use image::{Rgba, RgbaImage};
use reiwand_render::{Pixels, Renderer, SceneAssets};
use reiwand_scene::{Quality, Runtime, SCHEMA, Scene, Values};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

struct Case<'a> {
    space: &'a str,
    background: &'a str,
    picture: RgbaImage,
    mask: Option<bool>,
}

fn drawn(r: &Renderer, mut layer: Value, case: &Case<'_>) -> [u8; 3] {
    if case.mask.is_some() {
        layer["mask"] = json!({ "texture": "res", "channel": "r" });
    }
    let canvas = json!({ "size": [SIDE, SIDE], "background": case.background, "blend_space": case.space });
    let res = json!({ "path": "res.png", "linear": case.mask.unwrap_or(false) });
    let assets = json!({ "pic": { "path": "pic.png" }, "res": res, "mesh": { "path": "mesh.glb" } });
    let doc = json!({ "schema": SCHEMA, "canvas": canvas, "assets": assets, "layers": [layer] });
    let mut scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap();
    let glb = sketch(false);
    scene.adopt(&BTreeMap::new(), move |_: &str, _: usize| Ok::<_, String>(glb.clone())).unwrap();
    let grey = RgbaImage::from_pixel(SIDE, SIDE, Rgba([128, 128, 128, 255]));
    let images =
        [("pic".to_string(), Pixels::new(case.picture.clone())), ("res".to_string(), Pixels::new(grey))]
            .into();
    let mut view =
        r.scene_view(&scene, &SceneAssets { images, ..Default::default() }, &Values::new()).unwrap();
    let runtime = Runtime::new(Arc::new(scene), Values::new());
    let frame = runtime.frame(view.view((SIDE, SIDE)), Quality::Q3);
    let image = r.render_scene(&mut view, &runtime, &frame, (SIDE, SIDE), Quality::Q3, &[]).unwrap();
    rgb(&pixels(r, image), SIDE / 2, SIDE / 2)
}

fn mesh(mix: &str) -> Value {
    json!({ "blend_space": "canvas", "id": "fox", "type": "mesh", "alpha_mix": mix,
        "mesh": "mesh", "texture": "pic", "size": [SIDE, SIDE] })
}

fn image() -> Value {
    json!({ "blend_space": "canvas", "id": "fox", "type": "image", "image": "pic", "size": [SIDE, SIDE] })
}

fn flat(texel: [u8; 4], background: &'static str, mask: Option<bool>) -> Case<'static> {
    Case { space: "srgb", background, picture: RgbaImage::from_pixel(SIDE, SIDE, Rgba(texel)), mask }
}

#[test]
fn a_mesh_layer_mixing_alpha_on_the_canvas_draws_an_srgb_canvas_as_an_image_layer_does() {
    let Some(r) = renderer() else { return };
    let cases = [
        ([200, 100, 50, 128], "#0000ff", [100, 50, 152], [146, 72, 161]),
        ([80, 220, 160, 64], "#ffff00", [211, 246, 40], [230, 255, 84]),
    ];
    for (texel, background, expected, today) in cases {
        let case = flat(texel, background, None);
        let pictured = drawn(r, image(), &case);
        assert!(near(pictured, expected), "image layer {pictured:?} for {texel:?} over {background}");
        let canvas = drawn(r, mesh("canvas"), &case);
        assert!(
            near(canvas, expected),
            "canvas {canvas:?}, image layer {pictured:?}, {texel:?} over {background}"
        );
        let light = drawn(r, mesh("light"), &case);
        assert!(near(light, today), "light {light:?} for {texel:?} over {background}");
    }
}

#[test]
fn a_mesh_layer_mixing_alpha_on_the_canvas_reads_its_mask_picture_as_an_image_layer_does() {
    let Some(r) = renderer() else { return };
    for (linear, expected, today) in [(true, [128; 3], [188; 3]), (false, [55; 3], [128; 3])] {
        let case = flat([255; 4], "#000000", Some(linear));
        let pictured = drawn(r, image(), &case);
        assert!(near(pictured, expected), "image layer {pictured:?}, linear {linear}");
        let canvas = drawn(r, mesh("canvas"), &case);
        assert!(near(canvas, expected), "canvas {canvas:?}, image layer {pictured:?}, linear {linear}");
        let light = drawn(r, mesh("light"), &case);
        assert!(near(light, today), "light {light:?}, linear {linear}");
    }
}
