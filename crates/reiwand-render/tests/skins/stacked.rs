use super::kit::{SIDE, mesh, pixels, renderer, rgb};
use image::{Rgba, RgbaImage};
use reiwand_render::{Pixels, SceneAssets};
use reiwand_scene::{Cut, Quality, Runtime, SCHEMA, Scene, Sketch, SketchBone, Values};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

const COLOUR: [f32; 3] = [200.0, 100.0, 50.0];
const ALPHA: u8 = 128;

fn doubled_left() -> Vec<u8> {
    let mut s = Sketch::cut(&vec![255; (SIDE * SIDE) as usize], [SIDE, SIDE], Cut::Grid, 16);
    s.bones = vec![SketchBone { name: "root".into(), parent: None, at: [32.0, 32.0] }];
    s.bind();
    let left: Vec<_> =
        s.triangles.iter().filter(|t| t.iter().all(|&i| s.points[i as usize][0] <= 32.0)).copied().collect();
    s.triangles.extend(left);
    s.glb()
}

fn drawn() -> Vec<u8> {
    let r = renderer().expect("a renderer");
    let layer = mesh(json!({ "posing": "pixels", "filter_values": "stored", "alpha_mix": "canvas" }));
    let assets = json!({ "pic": { "path": "pic.png" }, "mesh": { "path": "mesh.glb" } });
    let canvas = json!({ "size": [SIDE, SIDE], "background": "#0000ff", "blend_space": "srgb" });
    let doc = json!({ "schema": SCHEMA, "canvas": canvas, "assets": assets, "layers": [layer] });
    let mut scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap_or_else(|e| panic!("{e}"));
    let glb = doubled_left();
    scene.adopt(&BTreeMap::new(), move |_: &str, _: usize| Ok::<_, String>(glb.clone())).unwrap();
    let [cr, cg, cb] = COLOUR.map(|c| c as u8);
    let picture = RgbaImage::from_pixel(SIDE, SIDE, Rgba([cr, cg, cb, ALPHA]));
    let images = [("pic".to_string(), Pixels::new(picture))].into();
    let mut view =
        r.scene_view(&scene, &SceneAssets { images, ..Default::default() }, &Values::new()).unwrap();
    let runtime = Runtime::new(Arc::new(scene), Values::new());
    let frame = runtime.frame(view.view((SIDE, SIDE)), Quality::Q3);
    let image = r.render_scene(&mut view, &runtime, &frame, (SIDE, SIDE), Quality::Q3, &[]).unwrap();
    pixels(r, image)
}

fn mixed(times: usize) -> [u8; 3] {
    let a = f32::from(ALPHA) / 255.0;
    let mut d = [0.0, 0.0, 255.0];
    for _ in 0..times {
        d = std::array::from_fn(|k| COLOUR[k] * a + d[k] * (1.0 - a));
    }
    d.map(|v| v.round() as u8)
}

#[test]
fn a_mesh_mixes_its_own_stacked_triangles_on_stored_values_like_stacked_image_layers() {
    if renderer().is_none() {
        return;
    }
    let px = drawn();
    for (x, times) in [(48, 1), (16, 2)] {
        let (got, want) = (rgb(&px, x, SIDE / 2), mixed(times));
        let off = got.iter().zip(want).map(|(g, w)| g.abs_diff(w)).max().unwrap_or(0);
        assert!(off <= 1, "{times} triangles at x {x}: {got:?}, stacked image layers give {want:?}");
    }
}
