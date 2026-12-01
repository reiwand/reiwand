use super::kit::renderer;
use image::{Rgba, RgbaImage};
use reiwand_core::Fit;
use reiwand_render::{Layer, Pixels, Renderer, SceneAssets};
use reiwand_scene::{Cut, Quality, Runtime, SCHEMA, Scene, Sketch, Values};
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

const OUT: u32 = 300;
const CANVAS: u32 = 600;
const PICTURE: u32 = 256;
const COLUMN: u32 = 152;

fn column() -> RgbaImage {
    RgbaImage::from_fn(PICTURE, PICTURE, |x, _| Rgba(if x == COLUMN { [255; 4] } else { [0, 0, 0, 255] }))
}

fn row(r: &Renderer, posing: &str, filter: &str) -> Vec<u8> {
    let glb = Sketch::cut(&vec![255; (PICTURE * PICTURE) as usize], [PICTURE, PICTURE], Cut::Grid, 8).glb();
    let place = json!({ "position": [300.0, 300.0], "scale": [1.353, 1.353], "rotation": 0.0, "skew": [0.0, 0.0], "origin": [0.5, 0.5] });
    let layer = json!({ "blend_space": "canvas", "id": "fox", "type": "mesh", "alpha_mix": "light", "filter_values": filter, "mesh": "mesh", "texture": "pic",
        "size": [PICTURE, PICTURE], "transform": place, "posing": posing });
    let doc = json!({ "schema": SCHEMA, "canvas": { "size": [CANVAS, CANVAS], "background": "#000000" },
        "assets": { "pic": { "path": "pic.png", "mipmaps": false }, "mesh": { "path": "mesh.glb" } }, "layers": [layer] });
    let mut scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap();
    scene.adopt(&BTreeMap::new(), move |_: &str, _: usize| Ok::<_, String>(glb.clone())).unwrap();
    let images = [("pic".to_string(), Pixels::new(column()))].into();
    let mut view =
        r.scene_view(&scene, &SceneAssets { images, ..Default::default() }, &Values::new()).unwrap();
    let runtime = Runtime::new(Arc::new(scene), Values::new());
    let frame = runtime.frame(view.view((OUT, OUT)), Quality::Q3);
    let image = r.render_scene(&mut view, &runtime, &frame, (OUT, OUT), Quality::Q3, &[]).unwrap();
    let layer = Layer {
        image: Some(image),
        fit: Fit::Stretch,
        background: [0; 3],
        opacity: 1.0,
        uv: None,
        relief: None,
        flip: [false; 2],
        grade: None,
    };
    let (mut target, mut out) = (r.create_target(OUT, OUT).unwrap(), Vec::new());
    r.render_layers(&mut target, &[layer], &mut out).unwrap();
    let at = (OUT / 2 * OUT * 4) as usize;
    (0..OUT as usize).map(|x| out[at + x * 4 + 2]).collect()
}

#[test]
fn a_mesh_posed_on_the_screen_grid_keeps_a_one_texel_column_to_one_pixel_on_its_stored_values() {
    let Some(r) = renderer() else { return };
    let line = row(r, "pixels", "stored");
    let lit: Vec<usize> = (0..line.len()).filter(|x| line[*x] > 8).collect();
    assert_eq!(lit.len(), 1, "{line:?}");
    assert!(line[lit[0]].abs_diff(227) <= 1, "{line:?}");
    let light = row(r, "pixels", "light");
    assert!(light[lit[0]].abs_diff(242) <= 1, "filtered in light: {light:?}");
}

#[test]
fn a_mesh_posed_in_its_intermediate_picture_spreads_the_same_column() {
    let Some(r) = renderer() else { return };
    let line = row(r, "intermediate", "stored");
    assert!(line.iter().filter(|v| **v > 8).count() > 1, "{line:?}");
}
