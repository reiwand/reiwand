mod reference;

use crate::gpu::renderer;
use image::{Rgba, RgbaImage, imageops};
use reiwand_core::Fit;
use reiwand_render::{Layer, Pixels, Renderer, SceneAssets};
use reiwand_scene::{Quality, Runtime, SCHEMA, Scene, Values};
use serde_json::json;
use std::sync::Arc;

pub const SIDE: u32 = 128;
pub const PLACE: ([f32; 2], f32) = ([0.85, 0.16], -10.0);
pub const BACK: u8 = 0x40;

pub fn picture() -> RgbaImage {
    RgbaImage::from_fn(SIDE, SIDE, |x, y| {
        let (x, y) = (x as i32, y as i32);
        let line = (x - y).rem_euclid(9) == 0 || (2 * x + y).rem_euclid(13) == 0 || y % 11 == 0;
        if line { Rgba([255, 240, 200, 255]) } else { Rgba([30, 40, 70, 255]) }
    })
}

pub fn levels() -> Vec<RgbaImage> {
    let mut made = vec![picture()];
    while made.last().is_some_and(|l| l.width() > 1) {
        let last = made.last().expect("one level");
        let half = (last.width() / 2).max(1);
        made.push(imageops::resize(last, half, half, imageops::FilterType::Triangle));
    }
    made.split_off(1)
}

fn drawn(r: &Renderer, anisotropy: u8) -> Vec<u8> {
    let ([sx, sy], rotation) = PLACE;
    let place = json!({ "position": [SIDE / 2, SIDE / 2], "scale": [sx, sy], "rotation": rotation });
    let layer = json!({ "id": "lines", "type": "image", 
        "image": "pic", "size": [SIDE, SIDE], "transform": place });
    let own: Vec<String> = (1..=levels().len()).map(|k| format!("l{k}.png")).collect();
    let asset =
        json!({ "path": "pic.png", "mipmaps": true, "levels": { "own": own }, "anisotropy": anisotropy });
    let back = format!("#{BACK:02x}{BACK:02x}{BACK:02x}");
    let doc = json!({ "schema": SCHEMA, "canvas": { "size": [SIDE, SIDE], "background": back },
        "assets": { "pic": asset }, "layers": [layer] });
    let scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap_or_else(|e| panic!("{e}"));
    let images = [("pic".to_string(), Pixels::leveled(picture(), levels()))].into();
    let mut view =
        r.scene_view(&scene, &SceneAssets { images, ..Default::default() }, &Values::new()).unwrap();
    let runtime = Runtime::new(Arc::new(scene), Values::new());
    let frame = runtime.frame(view.view((SIDE, SIDE)), Quality::Q3);
    let image = r.render_scene(&mut view, &runtime, &frame, (SIDE, SIDE), Quality::Q3, &[]).unwrap();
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
    let (mut target, mut out) = (r.create_target(SIDE, SIDE).unwrap(), Vec::new());
    r.render_layers(&mut target, &[layer], &mut out).unwrap();
    out.chunks(4).flat_map(|p| [p[2], p[1], p[0]]).collect()
}

fn apart(a: &[u8], b: &[u8], at_least: u8) -> (usize, u8) {
    let far = a.iter().zip(b).filter(|(x, y)| x.abs_diff(**y) >= at_least).count();
    (far, a.iter().zip(b).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0))
}

#[test]
fn an_image_asset_draws_with_the_anisotropy_it_states() {
    let Some(r) = renderer() else { return };
    let Some(sharp) = reference::drawn(r.adapter(), 8) else { return };
    let plain = reference::drawn(r.adapter(), 1).expect("the same adapter");
    let (one, eight) = (drawn(r, 1), drawn(r, 8));
    assert_eq!(
        apart(&one, &plain, 3).0,
        0,
        "anisotropy 1 is the plain sampler: {:?}",
        apart(&one, &plain, 3)
    );
    let changed = apart(&sharp, &plain, 8).0;
    assert!(changed > 20, "the adapter filters anisotropically: {changed} channels move by 8 or more");
    assert_eq!(
        apart(&eight, &sharp, 3).0,
        0,
        "anisotropy 8 against the sampler: {:?}",
        apart(&eight, &sharp, 3)
    );
}
