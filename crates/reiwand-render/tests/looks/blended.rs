use super::text::{collection, sans};
use super::*;

fn shown(r: &Renderer, ttf: &[u8], background: &str, input: Option<&str>) -> Vec<u8> {
    let mut text = json!({ "blend_space": "canvas", "id": "t", "type": "text", "text": "Wave ok", "font": "f",
        "size": 21.0, "color": "#ffffff", "transform": { "position": [50.0, 25.0] } });
    if let Some(input) = input {
        let copy = json!([{ "effect": "tint", "params": { "amount": 0.0 } }]);
        let words = json!({ "effects": copy, "effect_density": "screen", "effect_edge": "exact",
            "effect_output": "straight", "effect_plane": "screen", "effect_input": input });
        words.as_object().into_iter().flatten().for_each(|(k, v)| text[k] = v.clone());
    }
    let canvas = json!({ "size": [100, 50], "background": background, "blend_space": "srgb" });
    let scene =
        json!({ "canvas": canvas, "assets": { "f": { "path": "f.ttc", "face": 1 } }, "layers": [text] });
    let mut shot = Shot::with(r, scene, &[]);
    let assets =
        SceneAssets { fonts: [("f".to_string(), Arc::new(collection(ttf)))].into(), ..Default::default() };
    shot.view = r.scene_view(&shot.runtime.scene, &assets, shot.runtime.props()).unwrap();
    shot.pixels(r)
}

#[test]
fn blended_text_hands_its_effects_the_colour_mixed_over_what_is_behind_and_its_coverage_squared() {
    let Some(r) = renderer() else { return };
    let Some(ttf) = sans() else { return assert!(!fontdb_has_fonts(), "no sans-serif font") };
    let plain = shown(r, &ttf, "#000000", None);
    let blended = shown(r, &ttf, "#ff0000", Some("blended"));
    let kept = shown(r, &ttf, "#ff0000", Some("premultiplied"));
    let (mut partial, mut apart) = (0, 0);
    for y in 0..50 {
        for x in 0..100 {
            let a = f32::from(at(&plain, x, y)[1]) / 255.0;
            let [red, green, _] = at(&blended, x, y);
            let want = 255.0 * a * a * a;
            assert!(red >= 252, "({x}, {y}): red {red} under the text");
            assert!((f32::from(green) - want).abs() <= 3.0, "({x}, {y}): green {green} against {want}");
            partial += usize::from(a > 0.2 && a < 0.8);
            apart += usize::from(at(&kept, x, y)[0].saturating_add(8) < red);
        }
    }
    assert!(partial > 10 && apart > 10, "{partial} partly covered pixels, {apart} told apart");
}
