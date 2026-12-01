use super::text::{collection, sans};
use super::*;

fn rows(r: &Renderer, ttf: &[u8], hinting: &str, size: f32, place: [f32; 2]) -> usize {
    let text = json!({ "blend_space": "canvas", "id": "t", "type": "text", "text": "= = =", "font": "f", "size": size,
        "color": "#ffffff", "hinting": hinting, "transform": { "position": place } });
    let scene = json!({ "canvas": canvas("#000000"), "assets": { "f": { "path": "f.ttc", "face": 1 } }, "layers": [text] });
    let mut shot = Shot::with(r, scene, &[]);
    let assets =
        SceneAssets { fonts: [("f".to_string(), Arc::new(collection(ttf)))].into(), ..Default::default() };
    shot.view = r.scene_view(&shot.runtime.scene, &assets, shot.runtime.props()).unwrap();
    let pixels = shot.pixels(r);
    let rows = (0..50).filter(|&y| (0..100).any(|x| at(&pixels, x, y)[0] > 8)).count();
    assert!(rows > 0, "{hinting} at {size}: nothing drawn");
    rows
}

#[test]
fn hinted_small_text_puts_its_bars_on_fewer_rows_of_the_screen_wherever_it_stands() {
    let Some(r) = renderer() else { return };
    let Some(ttf) = sans() else { return assert!(!fontdb_has_fonts(), "no sans-serif font") };
    let (mut hinted, mut plain) = (0, 0);
    for (size, at) in
        [(11.0, [50.3, 25.41]), (13.3, [49.8, 24.6]), (15.0, [50.5, 25.25]), (18.6, [50.0, 25.7])]
    {
        let (h, p) = (rows(r, &ttf, "auto", size, at), rows(r, &ttf, "none", size, at));
        assert!(h < p, "at {size} px, {at:?}: {h} hinted rows, {p} plain");
        (hinted, plain) = (hinted + h, plain + p);
    }
    assert!(hinted + 6 <= plain, "{hinted} hinted rows, {plain} plain");
}

fn shown(r: &Renderer, ttf: &[u8], letters: &str) -> Vec<u8> {
    let text = json!({ "blend_space": "canvas", "id": "t", "type": "text", "text": "Wave ok", "font": "f", "size": 21.0,
        "color": "#ffffff", "letters": letters, "transform": { "position": [50.3, 25.4], "scale": [0.61, 0.61] } });
    let scene = json!({ "canvas": canvas("#000000"), "assets": { "f": { "path": "f.ttc", "face": 1 } }, "layers": [text] });
    let mut shot = Shot::with(r, scene, &[]);
    let assets =
        SceneAssets { fonts: [("f".to_string(), Arc::new(collection(ttf)))].into(), ..Default::default() };
    shot.view = r.scene_view(&shot.runtime.scene, &assets, shot.runtime.props()).unwrap();
    shot.pixels(r)
}

#[test]
fn letters_in_their_own_boxes_leave_out_only_the_pixels_whose_centre_is_outside_every_letter() {
    let Some(r) = renderer() else { return };
    let Some(ttf) = sans() else { return assert!(!fontdb_has_fonts(), "no sans-serif font") };
    let (one, own) = (shown(r, &ttf, "one_picture"), shown(r, &ttf, "own_boxes"));
    let (mut kept, mut left) = (0, 0);
    for y in 0..50 {
        for x in 0..100 {
            let (a, b) = (at(&one, x, y)[0], at(&own, x, y)[0]);
            assert!(b == 0 || a.abs_diff(b) <= 1, "({x}, {y}): {b} drawn where one picture gives {a}");
            kept += usize::from(b > 0);
            left += usize::from(a > 0 && b == 0);
        }
    }
    assert!(kept > 50 && left > 0, "{kept} pixels drawn, {left} left out");
}
