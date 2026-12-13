use super::kit::{SIDE, mesh, pixels, renderer, sketch};
use image::{Rgba, RgbaImage};
use reiwand_render::{Pixels, SceneAssets};
use reiwand_scene::{Quality, Runtime, SCHEMA, Scene, Values};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

fn lines() -> RgbaImage {
    RgbaImage::from_fn(SIDE, SIDE, |x, y| {
        let on = (x + y) % 5 == 0 || y % 7 == 0;
        if on { Rgba([250, 240, 200, 255]) } else { Rgba([20, 30, 60, 255]) }
    })
}

fn drawn(anisotropy: u8) -> Vec<u8> {
    let r = renderer().expect("a renderer");
    let place = json!({ "position": [SIDE / 2, SIDE / 2], "scale": [0.9, 0.14], "rotation": -10.0 });
    let layer = mesh(json!({ "transform": place }));
    let pic = json!({ "path": "pic.png", "mipmaps": true, "anisotropy": anisotropy });
    let assets = json!({ "pic": pic, "mesh": { "path": "mesh.glb" } });
    let canvas = json!({ "size": [SIDE, SIDE], "background": "#404040" });
    let doc = json!({ "schema": SCHEMA, "canvas": canvas, "assets": assets, "layers": [layer] });
    let mut scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap_or_else(|e| panic!("{e}"));
    let glb = sketch(false);
    scene.adopt(&BTreeMap::new(), move |_: &str, _: usize| Ok::<_, String>(glb.clone())).unwrap();
    let images = [("pic".to_string(), Pixels::new(lines()))].into();
    let mut view =
        r.scene_view(&scene, &SceneAssets { images, ..Default::default() }, &Values::new()).unwrap();
    let runtime = Runtime::new(Arc::new(scene), Values::new());
    let frame = runtime.frame(view.view((SIDE, SIDE)), Quality::Q3);
    let image = r.render_scene(&mut view, &runtime, &frame, (SIDE, SIDE), Quality::Q3, &[]).unwrap();
    pixels(r, image)
}

#[test]
fn a_mesh_texture_draws_with_the_anisotropy_its_asset_states() {
    if renderer().is_none() {
        return;
    }
    let (one, eight) = (drawn(1), drawn(8));
    let moved = one.iter().zip(&eight).filter(|(a, b)| a.abs_diff(**b) >= 8).count();
    assert!(moved > 10, "anisotropy 8 changes {moved} channels of a squashed mesh by 8 or more");
}
