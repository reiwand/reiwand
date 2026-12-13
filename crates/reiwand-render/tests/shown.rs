use crate::gpu::renderer;
use image::{ImageError, ImageFormat, ImageReader, Rgba, RgbaImage};
use reiwand_core::Fit;
use reiwand_render::{Layer, Pictures, Renderer, SceneAssets, SceneView};
use reiwand_scene::{Quality, Runtime, SCHEMA, Scene, Values};
use serde_json::json;
use std::cell::Cell;
use std::io::Cursor;
use std::sync::Arc;

mod levels;
mod limits;

use limits::huge;

const SIDE: u32 = 32;
const NAMES: [&str; 3] = ["a", "b", "c"];
const COLORS: [[u8; 4]; 3] = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255]];

fn sized(side: u32, color: [u8; 4]) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    RgbaImage::from_pixel(side, side, Rgba(color)).write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn png(color: [u8; 4]) -> Vec<u8> {
    sized(SIDE, color)
}

fn file(path: &str) -> Option<Vec<u8>> {
    let whole = NAMES.iter().position(|name| path.starts_with(name)).map(|k| png(COLORS[k]));
    whole.or_else(|| (path == "half.png").then(|| sized(SIDE / 2, COLORS[1])))
}

fn scene_with(own: bool) -> Scene {
    let layer = |k: usize| {
        let half = own && k == 2;
        let (at, side) =
            if half { ([2 * SIDE + SIDE / 4, SIDE / 4], SIDE / 2) } else { ([(k as u32) * SIDE, 0], SIDE) };
        json!({ "id": NAMES[k], "type": "image", "image": NAMES[k], 
            "size": [side, side], "visible": { "prop": NAMES[k] }, "transform": { "position": at, "origin": [0, 0] } })
    };
    let asset = |k: usize| {
        let mut asset = json!({ "path": format!("{}.png", NAMES[k]) });
        if own && k == 2 {
            (asset["mipmaps"], asset["levels"]) = (json!(true), json!({ "own": ["half.png"] }));
        }
        (NAMES[k].to_string(), asset)
    };
    let doc = json!({ "schema": SCHEMA, "canvas": { "size": [3 * SIDE, SIDE], "background": "#000000" },
        "assets": (0..3).map(asset).collect::<serde_json::Map<_, _>>(), "layers": (0..3).map(layer).collect::<Vec<_>>() });
    Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap()
}

fn scene() -> Scene {
    scene_with(false)
}

thread_local!(static DECODES: Cell<u32> = const { Cell::new(0) });

fn still(bytes: Vec<u8>, linear: bool) -> Result<RgbaImage, ImageError> {
    DECODES.set(DECODES.get() + 1);
    reiwand_render::decode_asset(
        ImageReader::new(Cursor::new(bytes)),
        reiwand_render::picture_limits(),
        linear,
    )
}

fn carried(scene: &Scene, room: u64) -> SceneAssets {
    let (mut assets, mut pictures) =
        (SceneAssets::default(), Pictures::new(room, reiwand_render::picture_limits()));
    for (id, asset) in &scene.assets {
        pictures.add::<ImageError>((&mut assets, id, asset), |path| Ok(file(path).unwrap()), still).unwrap();
    }
    assets
}

fn props(shown: [bool; 3]) -> Values {
    NAMES.iter().zip(shown).map(|(name, on)| (name.to_string(), json!(on))).collect()
}

fn drawn(r: &Renderer, view: &mut SceneView, runtime: &Runtime) -> [[u8; 3]; 3] {
    let size = (3 * SIDE, SIDE);
    let frame = runtime.frame(view.view(size), Quality::Q3);
    let image = r.render_scene(view, runtime, &frame, size, Quality::Q3, &[]).unwrap();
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
    let (mut target, mut out) = (r.create_target(size.0, size.1).unwrap(), Vec::new());
    r.render_layers(&mut target, &[layer], &mut out).unwrap();
    [0, 1, 2].map(|k| {
        let i = ((SIDE / 2 * size.0 + k * SIDE + SIDE / 2) * 4) as usize;
        [out[i + 2], out[i + 1], out[i]]
    })
}

fn staged(r: &Renderer, room: u64, shown: [bool; 3]) -> (SceneAssets, SceneView, Runtime) {
    let scene = scene();
    let assets = carried(&scene, room);
    let view = r.scene_view(&scene, &assets, &props(shown)).unwrap();
    (assets, view, Runtime::new(Arc::new(scene), props(shown)))
}

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const NONE: [u8; 3] = [0; 3];

#[test]
fn a_scene_draws_when_the_pictures_it_shows_fit_whatever_it_carries() {
    let Some(r) = renderer() else { return };
    let scene = scene();
    let read = |path: &str| Ok(if path == "a.png" { png(COLORS[0]) } else { huge(16_000) });
    let assets = SceneAssets::read(&scene, read).expect("pictures of hidden layers are not decoded");
    let mut view = r.scene_view(&scene, &assets, &props([true, false, false])).unwrap();
    let mut runtime = Runtime::new(Arc::new(scene), props([true, false, false]));
    assert_eq!(drawn(r, &mut view, &runtime), [RED, NONE, NONE]);
    assert!(view.left_out().is_empty(), "{:?}", view.left_out());
    runtime.set_props(props([true, true, false]));
    assert_eq!(drawn(r, &mut view, &runtime), [RED, NONE, NONE], "the rest still draws");
    let left = view.left_out();
    assert!(left.len() == 1 && left[0].contains("layer b") && left[0].contains("fit"), "{left:?}");
}

#[test]
fn a_scene_whose_pictures_fit_loads_them_all_as_before() {
    let Some(r) = renderer() else { return };
    let (assets, mut view, runtime) = staged(r, 3 * 4096, [true, false, false]);
    assert_eq!(assets.room, None);
    assert!(NAMES.iter().all(|id| r.uploads_of(&assets.images[*id]) == 1), "every picture is loaded");
    assert_eq!(drawn(r, &mut view, &runtime), [RED, NONE, NONE]);
}

#[test]
fn showing_another_layer_loads_its_picture_and_frees_the_idle_one_when_room_is_needed() {
    let Some(r) = renderer() else { return };
    let (assets, mut view, mut runtime) = staged(r, 2 * 4096, [true, false, false]);
    let held = |r: &Renderer| NAMES.map(|id| r.uploads_of(&assets.images[id]));
    assert_eq!(assets.room, Some(2 * 4096));
    assert_eq!(held(r), [0, 0, 0], "nothing is loaded before a frame shows it");
    assert_eq!(DECODES.get(), 2, "the picture past the room waits undecoded");
    assert_eq!(drawn(r, &mut view, &runtime), [RED, NONE, NONE]);
    assert_eq!(held(r), [1, 0, 0]);
    runtime.set_props(props([false, true, false]));
    assert_eq!(drawn(r, &mut view, &runtime), [NONE, GREEN, NONE]);
    assert_eq!(held(r), [1, 1, 0], "a picture stays while there is room");
    runtime.set_props(props([false, true, true]));
    assert_eq!(drawn(r, &mut view, &runtime), [NONE, GREEN, BLUE]);
    assert_eq!(held(r), [0, 1, 1], "the one shown longest ago makes room");
    assert_eq!(DECODES.get(), 4, "each is decoded again only when it is shown again");
    assert!(view.left_out().is_empty());
}

#[test]
fn a_shown_set_that_does_not_fit_leaves_layers_out_and_names_them() {
    let Some(r) = renderer() else { return };
    let (_, mut view, mut runtime) = staged(r, 2 * 4096, [true, true, true]);
    assert_eq!(drawn(r, &mut view, &runtime), [RED, GREEN, NONE]);
    let left = view.left_out();
    assert!(left.len() == 1 && left[0].starts_with("the layer c was left out"), "{left:?}");
    runtime.set_props(props([false, true, true]));
    assert_eq!(drawn(r, &mut view, &runtime), [NONE, GREEN, BLUE], "it is drawn as soon as it fits");
    assert!(view.left_out().is_empty());
}

#[test]
fn a_running_wallpaper_decodes_a_newly_shown_picture_off_the_frame() {
    let Some(r) = renderer() else { return };
    let (_, mut view, mut runtime) = staged(r, 2 * 4096, [true, false, false]);
    view.decode_aside(true);
    assert_eq!(drawn(r, &mut view, &runtime), [RED, NONE, NONE], "the first frame is whole");
    runtime.set_props(props([true, true, false]));
    assert_eq!(drawn(r, &mut view, &runtime), [RED, NONE, NONE], "the frame does not wait for the decode");
    assert!(view.loading() && view.left_out().is_empty());
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while view.loading() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(2));
        drawn(r, &mut view, &runtime);
    }
    assert_eq!(drawn(r, &mut view, &runtime), [RED, GREEN, NONE]);
}
