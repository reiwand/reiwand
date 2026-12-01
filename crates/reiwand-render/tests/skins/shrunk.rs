use super::kit::{SIDE, pixels, renderer, rgb};
use image::{Rgba, RgbaImage};
use reiwand_render::{Pixels, Renderer, SceneAssets};
use reiwand_scene::{Quality, Runtime, SCHEMA, Scene, Values};
use serde_json::json;
use std::sync::Arc;

const FINE: u32 = 7;

fn columns() -> Arc<Pixels> {
    let side = SIDE * FINE;
    Pixels::new(RgbaImage::from_fn(side, side, |x, _| {
        Rgba(if x % 2 == 0 { [0, 0, 0, 255] } else { [255; 4] })
    }))
}

fn spread(r: &Renderer, picture: &Arc<Pixels>, filter: &str, side: u32) -> (u8, u8) {
    let canvas = json!({ "size": [SIDE, SIDE], "background": "#000000", "blend_space": "srgb" });
    let layer = json!({ "blend_space": "canvas", "id": "fine", "type": "image", "filter_values": filter,
        "image": "pic", "size": [side, side], "transform": { "position": [SIDE / 2, SIDE / 2] } });
    let doc = json!({ "schema": SCHEMA, "canvas": canvas, "assets": { "pic": { "path": "pic.png" } }, "layers": [layer] });
    let scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap();
    let images = [("pic".to_string(), picture.clone())].into();
    let mut view =
        r.scene_view(&scene, &SceneAssets { images, ..Default::default() }, &Values::new()).unwrap();
    let runtime = Runtime::new(Arc::new(scene), Values::new());
    let frame = runtime.frame(view.view((SIDE, SIDE)), Quality::Q3);
    let image = r.render_scene(&mut view, &runtime, &frame, (SIDE, SIDE), Quality::Q3, &[]).unwrap();
    let px = pixels(r, image);
    let row = (SIDE / 4..SIDE * 3 / 4).map(|x| rgb(&px, x, SIDE / 2)[0]);
    row.fold((u8::MAX, 0), |(low, high), v| (low.min(v), high.max(v)))
}

#[test]
fn a_picture_filtering_stored_values_that_the_screen_shrinks_is_read_from_its_smaller_levels() {
    let Some(r) = renderer() else { return };
    for filter in ["light", "stored"] {
        let picture = columns();
        let (low, high) = spread(r, &picture, filter, SIDE);
        assert!(high - low <= 8, "{filter}, shrunk {FINE} times: from {low} to {high}");
        let picture = columns();
        spread(r, &picture, filter, SIDE * FINE);
        let (low, high) = spread(r, &picture, filter, SIDE);
        assert!(high - low <= 8, "{filter}, shrunk after drawn whole: from {low} to {high}");
    }
}
