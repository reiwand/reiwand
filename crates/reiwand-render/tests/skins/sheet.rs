use super::kit::{SIDE, mesh, pixels, renderer, sketch};
use image::{Rgba, RgbaImage};
use reiwand_render::{Pixels, SceneAssets};
use reiwand_scene::{Quality, Runtime, SCHEMA, Scene, Values};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

const SHIFT: u32 = 8;

fn sheet(shifted: u32) -> RgbaImage {
    RgbaImage::from_fn(SIDE, SIDE, |x, y| {
        let x = (x + shifted).min(SIDE - 1);
        let on = (x / 8 + y / 8).is_multiple_of(2);
        Rgba(if on { [230, 120, 30, 255] } else { [20, 40, 220, 255] })
    })
}

fn render(over: Option<&str>, shifted: u32, masked: bool) -> Vec<u8> {
    rendered(over, (shifted, masked), ("screen", Quality::Q3))
}

pub(super) fn rendered(
    over: Option<&str>,
    (shifted, masked): (u32, bool),
    (density, q): (&str, Quality),
) -> Vec<u8> {
    cropped(over, (shifted, masked), (density, q), SIDE)
}

fn cropped(
    over: Option<&str>,
    (shifted, masked): (u32, bool),
    (density, q): (&str, Quality),
    out: u32,
) -> Vec<u8> {
    drawn(over, (shifted, masked), (density, q), (out, &json!({})))
}

fn drawn(
    over: Option<&str>,
    (shifted, masked): (u32, bool),
    (density, q): (&str, Quality),
    (out, extra): (u32, &Value),
) -> Vec<u8> {
    let r = renderer().expect("a renderer");
    let mut layer = mesh(json!({ "effects": [], "effect_density": density }));
    extra.as_object().unwrap().iter().for_each(|(k, v)| layer[k] = v.clone());
    layer["clips"] =
        json!([{ "id": "bend", "loop": "repeat", "bones": { "arm": { "rotation": [[0, 90]] } } }]);
    layer["animations"] = json!([{ "clip": "bend" }]);
    if let Some(over) = over {
        layer["effects"] = json!([{ "effect": "shift", "over": over, "params": {} }]);
        if masked {
            layer["effects"][0]["mask"] = json!({ "texture": "ink", "channel": "r" });
        }
    }
    let own = json!({ "shift": { "descriptor": "fx/shift.json", "wgsl": "fx/shift.wgsl" } });
    let assets =
        json!({ "pic": { "path": "pic.png" }, "ink": { "path": "ink.png" }, "mesh": { "path": "mesh.glb" } });
    let canvas = json!({ "size": [out, out], "background": "#000000" });
    let doc =
        json!({ "schema": SCHEMA, "canvas": canvas, "assets": assets, "layers": [layer], "effects": own });
    let mut scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap_or_else(|e| panic!("{e}"));
    let glb = sketch(false);
    let wgsl = format!(
        "@fragment fn fs_shift(in: VertexOut) -> @location(0) vec4<f32> {{ return tap(from_layer(layer_uv(in.uv) + vec2<f32>({}, 0.0))); }}",
        SHIFT as f32 / SIDE as f32
    );
    let descriptor: Value = json!({ "id": "shift", "cost": {}, "params": [], "passes": [{ "entry": "fs_shift", "inputs": ["previous"] }] });
    let files = move |path: &str, _: usize| {
        Ok::<_, String>(match path {
            "fx/shift.json" => reiwand_fill::descriptors::completed(&descriptor.to_string()).into_bytes(),
            "fx/shift.wgsl" => wgsl.clone().into_bytes(),
            _ => glb.clone(),
        })
    };
    scene.adopt(&BTreeMap::new(), files).unwrap_or_else(|e| panic!("{e}"));
    let ink =
        RgbaImage::from_fn(SIDE, SIDE, |x, _| Rgba(if x < SIDE / 2 { [0, 0, 0, 255] } else { [255; 4] }));
    let images =
        [("pic".to_string(), Pixels::new(sheet(shifted))), ("ink".to_string(), Pixels::new(ink))].into();
    let mut view =
        r.scene_view(&scene, &SceneAssets { images, ..Default::default() }, &Values::new()).unwrap();
    let mut runtime = Runtime::new(Arc::new(scene), Values::new());
    runtime.seek(0.0);
    let frame = runtime.frame(view.view((out, out)), q);
    let image = r.render_scene(&mut view, &runtime, &frame, (out, out), q, &[]).unwrap();
    pixels(r, image)
}

pub(super) fn apart(a: &[u8], b: &[u8]) -> usize {
    a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x.iter().zip(*y).any(|(p, q)| p.abs_diff(*q) > 24)).count()
}

#[test]
fn an_effect_over_the_sheet_runs_before_the_mesh_is_posed() {
    if renderer().is_none() {
        return;
    }
    let (box_, sheet_, truth) =
        (render(Some("box"), 0, false), render(Some("sheet"), 0, false), render(None, SHIFT, false));
    let (as_box, as_sheet) = (apart(&box_, &truth), apart(&sheet_, &truth));
    assert!(as_box > 150, "the box shift differs from the shifted sheet: {as_box}");
    assert!(as_sheet * 6 < as_box, "the sheet shift is the shifted sheet: {as_sheet} against {as_box}");
}

#[test]
fn a_picture_mask_on_an_effect_over_the_sheet_is_read_over_the_sheet() {
    if renderer().is_none() {
        return;
    }
    let (plain, whole, part) =
        (render(None, 0, false), render(Some("sheet"), 0, false), render(Some("sheet"), 0, true));
    let (moved, kept) = (apart(&part, &plain), apart(&part, &whole));
    assert!(moved > 40, "the right half of the sheet is shifted: {moved}");
    assert!(kept > 40, "the left half of the sheet is not: {kept}");
}

#[test]
fn a_sheet_larger_than_the_output_is_read_whole_by_an_effect_over_it() {
    if renderer().is_none() {
        return;
    }
    let half = SIDE / 2;
    let (sheet_, truth) = (
        cropped(Some("sheet"), (0, false), ("screen", Quality::Q3), half),
        cropped(None, (SHIFT, false), ("screen", Quality::Q3), half),
    );
    let off = apart(&sheet_, &truth);
    assert!(off * 8 < (half * half) as usize, "the sheet shift is the shifted sheet at any output: {off}");
}

#[test]
fn a_mesh_with_only_sheet_effects_is_drawn_from_the_sheet_and_not_through_its_own_picture() {
    if renderer().is_none() {
        return;
    }
    let out = SIDE * 2;
    let place = json!({ "transform": { "position": [out / 2, out / 2], "scale": [2.0, 2.0] }, "posing": "pixels", "filter_values": "stored", "alpha_mix": "canvas" });
    let (sheet_, truth) = (
        drawn(Some("sheet"), (0, false), ("picture", Quality::Q3), (out, &place)),
        drawn(None, (SHIFT, false), ("picture", Quality::Q3), (out, &place)),
    );
    let off = apart(&sheet_, &truth);
    assert!(off * 40 < (out * out) as usize, "the sheet effect leaves the posed picture alone: {off}");
}
