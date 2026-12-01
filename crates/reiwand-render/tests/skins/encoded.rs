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

fn mesh(mix: &str, filter: &str) -> Value {
    json!({ "blend_space": "canvas", "id": "fox", "type": "mesh", "alpha_mix": mix, "filter_values": filter,
        "mesh": "mesh", "texture": "pic", "size": [SIDE, SIDE] })
}

fn image() -> Value {
    pictured("light")
}

fn pictured(filter: &str) -> Value {
    json!({ "blend_space": "canvas", "id": "fox", "type": "image", "filter_values": filter, "image": "pic", "size": [SIDE, SIDE] })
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
        let canvas = drawn(r, mesh("canvas", "light"), &case);
        assert!(
            near(canvas, expected),
            "canvas {canvas:?}, image layer {pictured:?}, {texel:?} over {background}"
        );
        let light = drawn(r, mesh("light", "light"), &case);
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
        let canvas = drawn(r, mesh("canvas", "light"), &case);
        assert!(near(canvas, expected), "canvas {canvas:?}, image layer {pictured:?}, linear {linear}");
        let light = drawn(r, mesh("light", "light"), &case);
        assert!(near(light, today), "light {light:?}, linear {linear}");
    }
}

#[test]
fn mesh_and_image_layers_filtering_stored_values_mix_their_texels_as_written_on_either_canvas() {
    let Some(r) = renderer() else { return };
    let edge = RgbaImage::from_fn(SIDE * 2, SIDE * 2, |x, _| {
        Rgba(if x < SIDE + 1 { [0, 0, 0, 255] } else { [255; 4] })
    });
    for space in ["srgb", "linear"] {
        let case = Case { space, background: "#000000", picture: edge.clone(), mask: None };
        let stored = drawn(r, mesh("canvas", "stored"), &case);
        assert!(near(stored, [128; 3]), "stored {stored:?} on {space}");
        let light = drawn(r, mesh("canvas", "light"), &case);
        assert!(near(light, [188; 3]), "light {light:?} on {space}");
        assert_eq!(drawn(r, pictured("stored"), &case), [128; 3], "image layer, stored, on {space}");
        let light = drawn(r, pictured("light"), &case);
        assert!(near(light, [188; 3]), "image layer, light {light:?} on {space}");
    }
}

#[test]
fn filtering_stored_values_keeps_them_when_a_mesh_or_a_picture_is_drawn_between_pixels() {
    let Some(r) = renderer() else { return };
    let column =
        RgbaImage::from_fn(SIDE, SIDE, |x, _| Rgba(if x == SIDE / 2 { [255; 4] } else { [0, 0, 0, 255] }));
    let case = Case { space: "srgb", background: "#000000", picture: column, mask: None };
    let shifted = |mut layer: Value| {
        layer["transform"] = json!({ "position": [SIDE as f32 / 2.0 + 0.365, SIDE as f32 / 2.0] });
        layer
    };
    let stored = drawn(r, shifted(mesh("canvas", "stored")), &case);
    let light = drawn(r, shifted(mesh("canvas", "light")), &case);
    assert_eq!((stored, light), ([162; 3], [209; 3]));
    assert_eq!(drawn(r, shifted(pictured("stored")), &case), [162; 3], "image layer, stored");
}

#[test]
fn a_mesh_filtering_stored_values_reads_a_linear_mask_picture_as_data() {
    let Some(r) = renderer() else { return };
    for (linear, expected) in [(true, [128; 3]), (false, [55; 3])] {
        let case = flat([255; 4], "#000000", Some(linear));
        let stored = drawn(r, mesh("canvas", "stored"), &case);
        assert!(near(stored, expected), "stored {stored:?}, linear {linear}");
    }
}
