use super::*;

fn speckles() -> RgbaImage {
    RgbaImage::from_fn(W, H, |x, y| {
        let v = (x * 37 + y * 91 + x * y * 13) % 256;
        Rgba([v as u8, (v * 3 % 256) as u8, (255 - v) as u8, 255])
    })
}

fn apart(a: &Shot, b: &Shot) -> (u32, f32) {
    let diffs = a.0.pixels().zip(b.0.pixels()).flat_map(|(p, q)| (0..3).map(move |c| p.0[c].abs_diff(q.0[c])));
    let (most, sum, n) = diffs.fold((0u8, 0u64, 0u64), |(m, s, n), d| (m.max(d), s + u64::from(d), n + 1));
    (u32::from(most), sum as f32 / n.max(1) as f32)
}

#[test]
fn a_magnified_layer_runs_its_effects_on_its_own_texels_without_blurring_them() {
    let white = json!({ "color": "#ffffff", "blend": "multiply" });
    let size = (W * 4, H * 4);
    let Some(mut tinted) = Fx::new("tint", white.clone()).input(speckles()).run() else { return };
    let Some(mut plain) = Fx::chain(json!([])).input(speckles()).run() else { return };
    let (a, b) = (tinted.shot_at(size), plain.shot_at(size));
    let (most, mean) = apart(&a, &b);
    assert!(most <= 3 && mean < 0.5, "most {most}, mean {mean}");
    let Some(mut lower) = Fx::new("tint", white).input(speckles()).quality(Quality::Q2).run() else { return };
    let (_, mean) = apart(&lower.shot_at(size), &b);
    assert!(mean < 24.0, "mean {mean}");
}

#[test]
fn a_still_layer_drawn_at_a_lower_level_is_drawn_again_when_the_level_rises_at_the_same_size() {
    let white = json!({ "color": "#ffffff", "blend": "multiply" });
    let size = (W * 4, H * 4);
    let Some(mut fresh) = Fx::new("tint", white.clone()).input(speckles()).run() else { return };
    let Some(mut risen) = Fx::new("tint", white).input(speckles()).quality(Quality::Q2).run() else { return };
    let low = risen.shot_at(size);
    risen.quality = Quality::Q3;
    let (high, want) = (risen.shot_at(size), fresh.shot_at(size));
    assert!(apart(&low, &want).1 > 1.0, "the lower level should blur the picture");
    let (most, mean) = apart(&high, &want);
    assert!(most <= 3 && mean < 0.5, "most {most}, mean {mean}");
}

fn blocks() -> RgbaImage {
    RgbaImage::from_fn(W, H, |x, y| if (x / 4 + y / 4) % 2 == 0 { Rgba([0, 0, 0, 255]) } else { Rgba([255; 4]) })
}

#[test]
fn a_neutral_effect_keeps_the_blocks_of_a_magnified_nearest_picture() {
    let neutral = json!({ "exposure": 0, "contrast": 1, "saturation": 1, "hue": 0 });
    for k in [2, 4] {
        let size = (W * k, H * k);
        let Some(mut adjusted) = Fx::new("color_adjust", neutral.clone()).input(blocks()).nearest().run() else { return };
        let Some(mut plain) = Fx::chain(json!([])).input(blocks()).nearest().run() else { return };
        let (a, b) = (adjusted.shot_at(size), plain.shot_at(size));
        let off = a.0.pixels().zip(b.0.pixels()).filter(|(p, q)| p != q).count();
        assert_eq!(off, 0, "x{k}: pixels differ from the picture without the effect");
    }
}

#[test]
fn a_neutral_effect_keeps_the_edges_of_a_magnified_linear_picture() {
    let neutral = json!({ "exposure": 0, "contrast": 1, "saturation": 1, "hue": 0 });
    for k in [2, 4] {
        let size = (W * k, H * k);
        let half = json!({ "size": [W / 2, H / 2], "transform": { "position": [W / 4, H / 4] } });
        let fx = |chain: Value| Fx::chain(chain).input(speckles()).src(half.clone()).run();
        let effect = json!([{ "effect": "color_adjust", "params": neutral.clone() }]);
        let (Some(mut adjusted), Some(mut plain)) = (fx(effect), fx(json!([]))) else { return };
        let (most, _) = apart(&adjusted.shot_at(size), &plain.shot_at(size));
        assert!(most <= 3, "x{k}: the edge differs by {most}");
    }
}
