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

fn line() -> RgbaImage {
    RgbaImage::from_fn(W * 2, H * 2, |x, _| if x == 42 { Rgba([255; 4]) } else { Rgba([0, 0, 0, 255]) })
}

fn shifted(density: &str) -> Option<Shot> {
    let wgsl = "@fragment fn fs_right(in: VertexOut) -> @location(0) vec4<f32> {
    return tap(in.uv + vec2<f32>(1.0 / 128.0, 0.0));
}";
    let json = json!({ "id": "right", "cost": {}, "params": [], "passes": [{ "entry": "fs_right" }] });
    let src = json!({ "effect_density": density });
    Fx::new("right", json!({})).own(json, wgsl).input(line()).src(src).shot()
}

#[test]
fn a_shrunk_picture_runs_its_effects_on_its_own_texels_with_the_picture_density() {
    let (Some(picture), Some(screen)) = (shifted("picture"), shifted("screen")) else { return };
    let at = |s: &Shot, x: u32| s.0.get_pixel(x, H / 2).0[0];
    let (left, right) = (at(&picture, 20), at(&picture, 21));
    assert!(left.abs_diff(188) <= 3 && right <= 3, "picture: columns 20 and 21 are {left} and {right}");
    let (left, right) = (at(&screen, 20), at(&screen, 21));
    assert!(left == right && left > 3, "screen: columns 20 and 21 are {left} and {right}, as before");
}

fn shrunk_copy(density: &str) -> Option<Shot> {
    let right = "@fragment fn fs_right(in: VertexOut) -> @location(0) vec4<f32> {
    return tap(from_layer(layer_uv(in.uv) + vec2<f32>(1.0 / 128.0, 0.0)));
}";
    let copy = "@fragment fn fs_shrink(in: VertexOut) -> @location(0) vec4<f32> {
    let k = vec2<f32>(1.0) - vec2<f32>(0.3 / 128.0, 0.3 / 64.0);
    return tap(from_layer(vec2<f32>(0.5) + (layer_uv(in.uv) - vec2<f32>(0.5)) * k));
}";
    let pass = |id: &str, entry: &str| json!({ "id": id, "cost": {}, "params": [], "passes": [{ "entry": entry }] });
    let chain = json!([{ "effect": "right", "params": {} }, { "effect": "shrink", "params": {} }]);
    Fx::chain(chain)
        .own(pass("right", "fs_right"), right)
        .own(pass("shrink", "fs_shrink"), copy)
        .input(line())
        .space("srgb")
        .src(json!({ "effect_density": density }))
        .shot()
}

#[test]
fn a_shrunk_picture_on_an_srgb_canvas_mixes_its_last_sample_on_stored_values() {
    let (Some(picture), Some(screen)) = (shrunk_copy("picture"), shrunk_copy("screen")) else { return };
    let at = |s: &Shot, x: u32| s.0.get_pixel(x, H / 2).0[0];
    let row = |s: &Shot| [19, 20, 21].map(|x| at(s, x));
    let [before, line, after] = row(&picture);
    assert!(line.abs_diff(141) <= 2 && before <= 2 && after <= 2, "picture: columns 19 to 21 are {:?}", row(&picture));
    let [_, line, after] = row(&screen);
    assert!(after > 3 && line > 3, "screen: columns 19 to 21 are {:?}, spread as before", row(&screen));
}

const GRID: &str = "@vertex fn vs_once(@builtin(vertex_index) i: u32) -> VertexOut {
    let uv = grid_uv(i);
    return VertexOut(grid_position(uv), uv);
}
@fragment fn fs_once(in: VertexOut) -> @location(0) vec4<f32> { return tap(in.uv); }";

fn sampled_once(tw: u32, th: u32, lines: [u32; 6]) {
    sampled_by(tw, th, lines, false);
}

fn sampled_by(tw: u32, th: u32, lines: [u32; 6], grid: bool) {
    let input = RgbaImage::from_fn(tw, th, |x, _| Rgba(if lines.contains(&x) { [255; 4] } else { [0, 0, 0, 255] }));
    let copy = if grid { GRID } else { "@fragment fn fs_once(in: VertexOut) -> @location(0) vec4<f32> { return tap(in.uv); }" };
    let pass = if grid { json!({ "entry": "fs_once", "vertex": "vs_once", "grid": [1, 1] }) } else { json!({ "entry": "fs_once" }) };
    let json = json!({ "id": "once", "cost": {}, "params": [], "passes": [pass] });
    let src = json!({ "effect_density": "picture" });
    let Some(shot) = Fx::new("once", json!({})).own(json, copy).input(input).space("srgb").src(src).shot() else {
        return;
    };
    for x in 0..W {
        let t = (x as f32 + 0.5) * tw as f32 / W as f32 - 0.5;
        let want: f32 = lines.iter().map(|&c| 255.0 * (1.0 - (t - c as f32).abs()).max(0.0)).sum();
        let got = f32::from(shot.0.get_pixel(x, H / 2).0[0]);
        assert!((got - want).abs() <= 2.0, "{tw}x{th}, column {x}: {got} against one sample, {want}");
    }
}

#[test]
fn a_picture_shrunk_by_an_uneven_ratio_is_sampled_once_per_screen_pixel() {
    sampled_once(2 * W + 2, 2 * H + 1, [9, 40, 64, 65, 100, 122]);
}

#[test]
fn a_picture_shrunk_by_another_ratio_on_each_axis_is_sampled_once_per_screen_pixel() {
    sampled_once(2 * W + 1, 2 * H + 1, [9, 40, 64, 65, 100, 121]);
}

#[test]
fn a_picture_shrunk_by_an_uneven_ratio_through_its_own_vertex_stage_is_sampled_once_per_screen_pixel() {
    sampled_by(2 * W + 2, 2 * H + 1, [9, 40, 64, 65, 100, 122], true);
}
