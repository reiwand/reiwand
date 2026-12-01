use super::kit::renderer;
use image::{ImageFormat, Rgba, RgbaImage};
use reiwand_core::Fit;
use reiwand_render::{Layer, Renderer, SceneAssets};
use reiwand_scene::{Quality, Runtime, SCHEMA, Scene, Values};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;

const OUT: u32 = 16;

fn png(side: u32, color: [u8; 4]) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    RgbaImage::from_pixel(side, side, Rgba(color)).write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn scene(levels: Value, rotation: f32) -> Scene {
    let place = json!({ "position": [8.0, 8.0], "rotation": rotation, "origin": [0.5, 0.5] });
    let layer = json!({ "blend_space": "canvas", "id": "pic", "type": "image", "filter_values": "light", "image": "pic", "size": [OUT, OUT], "transform": place });
    let asset = json!({ "path": "pic.png", "mipmaps": true, "levels": levels });
    let doc = json!({ "schema": SCHEMA, "canvas": { "size": [OUT, OUT], "background": "#000000" },
        "assets": { "pic": asset }, "layers": [layer] });
    Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap()
}

fn read(scene: &Scene, second: u32) -> Result<SceneAssets, String> {
    let files: HashMap<&str, Vec<u8>> = [
        ("pic.png", png(64, [255; 4])),
        ("one.png", png(second, [255, 0, 0, 255])),
        ("two.png", png(16, [0, 255, 0, 255])),
    ]
    .into();
    SceneAssets::read(scene, |p| files.get(p).cloned().ok_or(format!("{p} is missing")))
}

fn centre(r: &Renderer, levels: Value, rotation: f32) -> [u8; 3] {
    let scene = scene(levels, rotation);
    let assets = read(&scene, 32).unwrap();
    let mut view = r.scene_view(&scene, &assets, &Values::new()).unwrap();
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
    let i = ((OUT / 2 * OUT + OUT / 2) * 4) as usize;
    [out[i + 2], out[i + 1], out[i]]
}

#[test]
fn a_picture_with_its_own_levels_shows_them_when_shrunk() {
    let Some(r) = renderer() else { return };
    let own = json!({ "own": ["one.png", "two.png"] });
    assert_eq!(centre(r, json!("built"), 0.0), [255; 3], "levels built from the picture stay white");
    let flat = centre(r, own.clone(), 0.0);
    assert!(
        flat[1] > 200 && flat[0] < 30 && flat[2] < 30,
        "a quarter size reads the second own level: {flat:?}"
    );
    let turned = centre(r, own, 0.6);
    assert!(turned[1] > 200 && turned[0] < 30, "a turned layer reads the same level: {turned:?}");
}

#[test]
fn an_own_level_of_the_wrong_size_is_refused() {
    let scene = scene(json!({ "own": ["one.png", "two.png"] }), 0.0);
    let refused = read(&scene, 30).unwrap_err();
    assert!(refused.contains("one.png is 30x30") && refused.contains("must be 32x32"), "{refused}");
}
