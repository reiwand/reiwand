use super::text::{SHIPPED, bare, collection};
use super::*;

fn rows(r: &Renderer, ttf: &[u8], hinting: &str, size: f32, place: [f32; 2]) -> usize {
    let text = json!({ "id": "t", "type": "text", "text": "= = =", "font": "f", "size": size,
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
    let ttf = &bare(SHIPPED);
    let (mut hinted, mut plain) = (0, 0);
    for (size, at) in
        [(11.0, [50.3, 25.41]), (13.3, [49.8, 24.6]), (15.0, [50.5, 25.25]), (17.0, [50.0, 25.7])]
    {
        let (h, p) = (rows(r, ttf, "auto", size, at), rows(r, ttf, "none", size, at));
        assert!(h < p, "at {size} px, {at:?}: {h} hinted rows, {p} plain");
        (hinted, plain) = (hinted + h, plain + p);
    }
    assert!(hinted + 6 <= plain, "{hinted} hinted rows, {plain} plain");
}
