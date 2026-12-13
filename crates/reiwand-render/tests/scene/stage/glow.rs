use super::*;

fn dots(r: &Renderer, size: [u32; 2], bloom: Value, list: &[(u32, [u8; 3], u32)]) -> Vec<u8> {
    let layers: Vec<Value> = list
        .iter()
        .enumerate()
        .map(|(i, (x, c, side))| {
            let color = format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
            json!({ "id": format!("d{i}"), "type": "solid", "color": color,
                "size": [side, side], "transform": { "position": [x, size[1] / 2] } })
        })
        .collect();
    let canvas = json!({ "size": size, "background": "#000000", "bloom": bloom });
    Shot::new(r, canvas, json!(layers), &[]).pixels(r)
}

fn glow(extra: Value) -> Value {
    let mut base = json!({ "threshold": 0.5, "strength": 2, "radius": 8 });
    base.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    base
}

#[test]
fn saturation_two_strengthens_the_red_halo_against_grey() {
    let Some(r) = renderer() else { return };
    let red = [(50, [255, 64, 32], 6)];
    let plain = at(&dots(r, [100, 50], glow(json!({})), &red), 56, 25);
    let vivid = at(&dots(r, [100, 50], glow(json!({ "saturation": 2 })), &red), 56, 25);
    let grey = at(&dots(r, [100, 50], glow(json!({ "saturation": 0 })), &red), 56, 25);
    let share = |p: [u8; 3]| f32::from(p[0]) / (f32::from(p[1]) + f32::from(p[2]) + 1.0);
    assert!(share(vivid) > share(plain) && share(plain) > share(grey), "{vivid:?} {plain:?} {grey:?}");
    assert!(grey[0].abs_diff(grey[1]) <= 2, "{grey:?}");
}

#[test]
fn a_hard_knee_leaves_what_lies_under_the_threshold_untouched() {
    let Some(r) = renderer() else { return };
    let under = [(50, [200; 3], 6)];
    let hard = dots(r, [100, 50], glow(json!({ "threshold": 0.65, "strength": 8, "knee": 0 })), &under);
    check(&hard, &[((54, 25), [0; 3]), ((56, 25), [0; 3])]);
    let soft = dots(r, [100, 50], glow(json!({ "threshold": 0.65, "strength": 8, "knee": 0.5 })), &under);
    assert!(at(&soft, 54, 25)[0] > 0);
}

#[test]
fn more_levels_reach_farther_and_one_level_ignores_the_scatter() {
    let Some(r) = renderer() else { return };
    let one = [(50, [255; 3], 6)];
    let hdr = |levels: u32, scatter: f32| {
        let hdr =
            json!({ "threshold": 0.5, "strength": 4, "knee": 0.5, "levels": levels, "scatter": scatter });
        glow(json!({ "strength": 0, "hdr": hdr }))
    };
    let narrow = dots(r, [100, 50], hdr(1, 0.0), &one);
    let same = dots(r, [100, 50], hdr(1, 2.0), &one);
    assert_eq!(narrow, same);
    let wide = dots(r, [100, 50], hdr(4, 1.0), &one);
    let far = |p: &[u8]| at(p, 78, 25)[0];
    assert!(far(&wide) > far(&narrow) + 2, "{} {}", far(&wide), far(&narrow));
    let none = dots(r, [100, 50], hdr(4, 0.0), &one);
    assert_eq!(none, narrow);
}

#[test]
fn the_glow_of_a_thin_line_falls_without_bands_at_any_radius() {
    let Some(r) = renderer() else { return };
    let line = json!([{ "id": "l", "type": "solid", "color": "#ffffff", "size": [1, 80],
        "transform": { "position": [100.5, 50] } }]);
    for radius in [24, 40, 48] {
        let bloom = json!({ "threshold": 0.4, "knee": 1, "strength": 8, "radius": radius });
        let canvas =
            json!({ "size": [300, 100], "background": "#000000", "blend_space": "linear", "bloom": bloom });
        let p = Shot::new(r, canvas, line.clone(), &[]).pixels_at(r, (300, 100));
        let row: Vec<u8> = (101..100 + radius).map(|x| p[(50 * 300 + x) * 4 + 2]).collect();
        assert!(row[0] > 20 && row.windows(2).all(|w| w[1] <= w[0]), "radius {radius}: {row:?}");
    }
}

#[test]
fn a_strong_glow_in_an_srgb_canvas_fades_without_steps() {
    let Some(r) = renderer() else { return };
    let bloom = json!({ "threshold": 0.6, "knee": 0.5, "strength": 8, "radius": 48 });
    let bar = json!([{ "id": "b", "type": "solid", "color": "#ffffff", "size": [8, 100],
        "transform": { "position": [100, 50] } }]);
    let canvas =
        json!({ "size": [300, 100], "background": "#000000", "blend_space": "srgb", "bloom": bloom });
    let p = Shot::new(r, canvas, bar, &[]).pixels_at(r, (300, 100));
    let row: Vec<u8> = (104..160).map(|x| p[(50 * 300 + x) * 4 + 2]).collect();
    let faintest = row.iter().copied().filter(|v| *v > 0).min().unwrap_or(0);
    let steepest = row.windows(2).map(|w| w[0].abs_diff(w[1])).max().unwrap_or(0);
    assert!(row[0] > 60 && faintest <= 3 && steepest < 8, "{row:?}");
}
