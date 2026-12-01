use crate::gpu::renderer;
use image::{Rgba, RgbaImage};
use reiwand_render::{Pixels, Rehearsal, SceneAssets, Stages};
use serde_json::json;

fn scene() -> reiwand_scene::Scene {
    let photo = json!({ "blend_space": "canvas", "id": "photo", "type": "image", "image": "photo", "filter_values": "light", "size": [96, 54],
        "transform": { "position": [80, 45] }, "effects": [{ "effect": "blur", "params": { "radius": 6 } }] });
    let card = json!({ "blend_space": "canvas", "id": "card", "type": "solid", "color": "#4060ff", "size": [30, 20] });
    let doc = json!({ "schema": reiwand_scene::SCHEMA, "canvas": { "size": [160, 90], "background": "#203040" },
        "assets": { "photo": { "path": "photo.png" } }, "layers": [card, photo], "timelines": [] });
    reiwand_scene::Scene::load(&crate::gpu::whole(&doc.to_string()), &Default::default()).unwrap()
}

fn photo() -> RgbaImage {
    RgbaImage::from_fn(32, 18, |x, y| Rgba([x as u8 * 8, y as u8 * 14, 90, if x < 4 { 0 } else { 255 }]))
}

#[test]
fn the_stages_of_a_layer_are_its_stored_picture_each_effect_pass_and_the_canvas_it_reaches() {
    let Some(r) = renderer() else { return };
    let (scene, photo) = (scene(), photo());
    let assets = SceneAssets {
        images: [("photo".to_string(), Pixels::new(photo.clone()))].into(),
        ..Default::default()
    };
    let plain = Rehearsal { edge: 160, wall: 0.0, frames: 2, ..Rehearsal::default() };
    let staged =
        |layer: &str| Rehearsal { stages: Some(Stages { layer: layer.into(), frame: 2 }), ..plain.clone() };
    let reel = r.rehearse(&scene, &assets, &Default::default(), &staged("photo")).unwrap();
    let names: Vec<&str> = reel.stages.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names.first(), Some(&"loaded"), "{names:?}");
    assert_eq!(names.last(), Some(&"composited"), "{names:?}");
    assert!(names.iter().any(|n| n.starts_with("effect blur pass")), "{names:?}");
    let loaded = &reel.stages[0];
    assert!(loaded.straight, "a stored image keeps its colour apart from its alpha");
    assert_eq!(
        loaded.picture.as_ref().unwrap().to_rgba8(),
        photo,
        "the stored picture is not the loaded one"
    );
    let composited = reel.stages.last().unwrap();
    assert!(!composited.straight);
    let canvas = composited.picture.as_ref().unwrap();
    assert_eq!((canvas.width(), canvas.height()), reel.render_size);
    assert!(reel.stages.iter().all(|s| s.picture.is_some()), "{:?}", reel.stages);
    let without = r.rehearse(&scene, &assets, &Default::default(), &plain).unwrap();
    assert_eq!(reel.frames, without.frames, "writing the stages changed the picture");
    let card = r.rehearse(&scene, &assets, &Default::default(), &staged("card")).unwrap();
    let names: Vec<&str> = card.stages.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["composited"], "a solid has no stored picture and no effects");
    let none = r.rehearse(&scene, &assets, &Default::default(), &staged("nowhere")).unwrap();
    assert!(none.stages.is_empty());
}
