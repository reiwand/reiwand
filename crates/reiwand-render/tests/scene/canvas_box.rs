use super::{Shot, renderer};
use image::{Rgba, RgbaImage};
use reiwand_render::Pixels;
use serde_json::json;

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];

fn red_columns(pixels: &[u8], (w, h): (u32, u32)) -> Vec<u32> {
    let red = |x: u32| {
        let i = (((h / 2) * w + x) * 4) as usize;
        pixels[i + 2] > 200 && pixels[i + 1] < 60
    };
    (0..w).filter(|&x| red(x)).collect()
}

#[test]
fn an_effect_shows_the_part_of_the_canvas_that_the_screen_leaves_out() {
    let Some(r) = renderer() else { return };
    let strip = Pixels::new(RgbaImage::from_fn(160, 90, |x, _| Rgba(if x < 6 { RED } else { GREEN })));
    let layers = json!([{ "blend_space": "canvas", "id": "i", "type": "image", "filter_values": "light", "image": "strip", "size": [160, 90],
        "effects": [{ "effect": "transform", "params": { "offset": [0.15, 0] } }] }]);
    let canvas = json!({ "size": [160, 90], "background": "#000000" });
    let mut shot = Shot::new(r, canvas, layers, &[("strip", strip)]);
    let wide = red_columns(&shot.pixels_at(r, (160, 90)), (160, 90));
    assert!(!wide.is_empty(), "the strip moved by the effect is not on a screen of the canvas shape");
    let tall = red_columns(&shot.pixels_at(r, (160, 100)), (160, 100));
    assert!(
        tall.len() + 2 >= wide.len() * 10 / 9,
        "on a taller screen the strip from the cropped side is missing: {} red columns, {} on the canvas shape",
        tall.len(),
        wide.len()
    );
}

#[test]
fn without_margin_a_moved_picture_stops_at_the_edge_of_its_layer() {
    let Some(r) = renderer() else { return };
    let red = Pixels::new(RgbaImage::from_pixel(70, 90, Rgba(RED)));
    let layers = json!([{ "blend_space": "canvas", "id": "i", "type": "image", "filter_values": "light", "image": "red", "size": [70, 90],
        "transform": { "position": [45, 45] },
        "effects": [{ "effect": "transform", "params": { "offset": [0.5, 0] } }] }]);
    let canvas = json!({ "size": [160, 90], "background": "#000000" });
    let mut shot = Shot::new(r, canvas, layers, &[("red", red)]);
    let columns = red_columns(&shot.pixels_at(r, (160, 90)), (160, 90));
    assert!(columns.iter().all(|&x| x < 81), "the picture spills past the layer edge at 80: {columns:?}");
}

#[test]
fn an_adjustment_layer_moves_what_is_drawn_under_it_on_any_screen_shape() {
    let Some(r) = renderer() else { return };
    let strip = Pixels::new(RgbaImage::from_fn(160, 90, |x, _| {
        Rgba(if (40..50).contains(&x) { RED } else { GREEN })
    }));
    let layers = json!([
        { "blend_space": "canvas", "id": "i", "type": "image", "filter_values": "light", "image": "strip", "size": [160, 90] },
        { "blend_space": "canvas", "id": "a", "type": "adjustment",
          "effects": [{ "effect": "transform", "params": { "offset": [0.1, 0] } }] }]);
    let canvas = json!({ "size": [160, 90], "background": "#000000" });
    let mut shot = Shot::new(r, canvas, layers, &[("strip", strip)]);
    let wide = red_columns(&shot.pixels_at(r, (160, 90)), (160, 90));
    let tall = red_columns(&shot.pixels_at(r, (160, 100)), (160, 100));
    let mapped = |x: u32| ((x as f32 * 100.0 / 90.0) - 80.0 * 100.0 / 90.0 + 80.0).round() as i64;
    assert!(!wide.is_empty() && !tall.is_empty(), "the strip is gone: {wide:?} {tall:?}");
    assert!((mapped(wide[0]) - tall[0] as i64).abs() <= 2, "moved elsewhere: {wide:?} → {tall:?}");
}

#[test]
fn a_captured_backdrop_is_read_only_where_the_screen_drew_it() {
    let Some(r) = renderer() else { return };
    let ramp = Pixels::new(RgbaImage::from_fn(160, 90, |x, _| Rgba([(x * 3 % 256) as u8, 0, 0, 255])));
    let layers = json!([
        { "blend_space": "canvas", "id": "i", "type": "image", "filter_values": "light", "image": "ramp", "size": [160, 90] },
        { "blend_space": "canvas", "id": "a", "type": "adjustment", "redraw": true,
          "effects": [{ "effect": "transform", "params": { "offset": [0.05, 0] } }] }]);
    let canvas = json!({ "size": [160, 90], "background": "#000000" });
    let mut shot = Shot::new(r, canvas, layers, &[("ramp", ramp)]);
    let (w, h) = (160, 100);
    let pixels = shot.pixels_at(r, (w, h));
    let red = |x: u32| pixels[(((h / 2) * w + x) * 4 + 2) as usize];
    let edge: Vec<u8> = (0..12).map(red).collect();
    assert!(
        edge.windows(2).all(|p| p[1] + 2 >= p[0]),
        "the capture shows a seam from outside the screen: {edge:?}"
    );
}
