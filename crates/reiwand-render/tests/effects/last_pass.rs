use crate::gpu::renderer;
use image::{Rgba, RgbaImage};
use reiwand_core::Fit;
use reiwand_render::{Layer, Pixels, SceneAssets};
use reiwand_scene::{Quality, Runtime, SCHEMA, Scene, Values};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

const SIDE: u32 = 256;
const BACK: [f64; 3] = [100.0, 150.0, 200.0];

fn ramp(x: u32, y: u32) -> [u8; 3] {
    [x as u8, y as u8, ((7 * x + 13 * y) % 256) as u8]
}

fn drawn(alpha: &str, hdr: bool) -> Vec<u8> {
    let r = renderer().expect("a renderer");
    let layer = json!({ "id": "ramp", "type": "image", 
        "image": "pic", "size": [SIDE, SIDE], "transform": { "position": [SIDE / 2, SIDE / 2] },
        "effect_plane": "layer",
        "effects": [{ "effect": "fade", "params": {} }] });
    let canvas = json!({ "size": [SIDE, SIDE], "background": "#6496c8", "blend_space": "srgb", "hdr": hdr });
    let own = json!({ "fade": { "descriptor": "fx/fade.json", "wgsl": "fx/fade.wgsl" } });
    let doc = json!({ "schema": SCHEMA, "canvas": canvas, "assets": { "pic": { "path": "pic.png" } },
        "layers": [layer], "effects": own });
    let mut scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap_or_else(|e| panic!("{e}"));
    let wgsl = format!(
        "@fragment fn fs_fade(in: VertexOut) -> @location(0) vec4<f32> {{
            let u = layer_uv(in.uv);
            let c = tap(from_layer(u));
            let a = {alpha};
            return vec4<f32>(c.rgb * a, a);
        }}"
    );
    let descriptor: Value = json!({ "id": "fade", "cost": {}, "params": [], "passes": [{ "entry": "fs_fade", "inputs": ["previous"] }] });
    let files = move |path: &str, _: usize| {
        Ok::<_, String>(match path {
            "fx/fade.json" => reiwand_fill::descriptors::completed(&descriptor.to_string()).into_bytes(),
            _ => wgsl.as_bytes().to_vec(),
        })
    };
    scene.adopt(&BTreeMap::new(), files).unwrap_or_else(|e| panic!("{e}"));
    let picture = RgbaImage::from_fn(SIDE, SIDE, |x, y| {
        let [r, g, b] = ramp(x, y);
        Rgba([r, g, b, 255])
    });
    let images = [("pic".to_string(), Pixels::new(picture))].into();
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
    out
}

fn away(px: &[u8], alpha: impl Fn(f64) -> f64) -> (usize, usize) {
    let (mut off, mut counted) = (0, 0);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let a = alpha((f64::from(x) + 0.5) / f64::from(SIDE));
            let texel = ramp(x, y);
            let i = ((y * SIDE + x) * 4) as usize;
            let got = [px[i + 2], px[i + 1], px[i]];
            let wanted = (0..3).map(|k| f64::from(texel[k]) * a + BACK[k] * (1.0 - a)).collect::<Vec<_>>();
            if wanted.iter().any(|w| (w.fract() - 0.5).abs() < 0.01) {
                continue;
            }
            counted += 1;
            off += usize::from((0..3).any(|k| got[k] != wanted[k].round() as u8));
        }
    }
    (off, counted)
}

#[test]
fn the_last_effect_pass_of_a_plain_layer_blends_its_colour_once() {
    if renderer().is_none() {
        return;
    }
    let fading = |u: f64| 0.05 + 0.9 * u;
    let (off, counted) = away(&drawn("0.05 + 0.9 * u.x", false), fading);
    assert!(counted > 40_000 && off == 0, "{off} of {counted} pixels are a level away from one blend");
    let (off, _) = away(&drawn("1.0", false), |_| 1.0);
    assert_eq!(off, 0, "an opaque effect keeps the picture");
}
