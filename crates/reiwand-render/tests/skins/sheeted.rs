use super::kit::{SIDE, mesh, picture, renderer, sketch};
use reiwand_render::{Pixels, SceneAssets};
use reiwand_scene::{Quality, Runtime, SCHEMA, Scene, Values};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

fn left_out(filter: &str) -> Vec<String> {
    let r = renderer().expect("a renderer");
    let blur = json!([{ "effect": "blur", "over": "sheet", "params": { "radius": 2 } }]);
    let layer = mesh(json!({ "filter_values": filter, "alpha_mix": "canvas", "effects": blur }));
    let canvas = json!({ "size": [SIDE, SIDE], "background": "#000000", "blend_space": "srgb" });
    let assets = json!({ "pic": { "path": "pic.png" }, "mesh": { "path": "mesh.glb" } });
    let doc = json!({ "schema": SCHEMA, "canvas": canvas, "assets": assets, "layers": [layer] });
    let mut scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap_or_else(|e| panic!("{e}"));
    let glb = sketch(false);
    scene.adopt(&BTreeMap::new(), move |_: &str, _: usize| Ok::<_, String>(glb.clone())).unwrap();
    let images = [("pic".to_string(), Pixels::new(picture()))].into();
    let mut view =
        r.scene_view(&scene, &SceneAssets { images, ..Default::default() }, &Values::new()).unwrap();
    let runtime = Runtime::new(Arc::new(scene), Values::new());
    let frame = runtime.frame(view.view((SIDE, SIDE)), Quality::Q3);
    r.render_scene(&mut view, &runtime, &frame, (SIDE, SIDE), Quality::Q3, &[]).unwrap();
    view.left_out()
}

#[test]
fn stored_values_over_the_sheet_of_a_mesh_are_reported_as_left_out() {
    if renderer().is_none() {
        return;
    }
    let why = "the result of its sheet effects is smoothed in light";
    let stored = left_out("stored");
    assert!(
        stored.iter().any(|l| l.contains("stored values over the sheet of fox") && l.ends_with(why)),
        "{stored:?}"
    );
    assert!(left_out("light").is_empty(), "nothing is left out in light");
}
