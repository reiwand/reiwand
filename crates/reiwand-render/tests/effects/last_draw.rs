use super::*;

fn drawn(wgsl_body: &str, input: RgbaImage, layer: Value) -> Option<Shot> {
    let wgsl = format!("@fragment fn fs_last(in: VertexOut) -> @location(0) vec4<f32> {{ {wgsl_body} }}");
    let json = json!({ "id": "last", "cost": {}, "params": [], "passes": [{ "entry": "fs_last" }] });
    Fx::new("last", json!({})).own(json, &wgsl).input(input).space("srgb").src(layer).shot()
}

fn columns() -> RgbaImage {
    RgbaImage::from_fn(W, H, |x, _| Rgba(if x % 2 == 0 { [255; 4] } else { [0, 0, 0, 255] }))
}

#[test]
fn an_inset_last_draw_reads_its_effects_a_little_inside_every_side() {
    let copy = "return tap(in.uv);";
    let (Some(exact), Some(inset)) = (
        drawn(copy, columns(), json!({ "effect_edge": "exact" })),
        drawn(copy, columns(), json!({ "effect_edge": "inset" })),
    ) else {
        return;
    };
    let at = |s: &Shot, x: u32| f32::from(s.0.get_pixel(x, H / 2).0[0]);
    assert!([0, W / 2, W - 1].iter().all(|&x| at(&exact, x) == if x % 2 == 0 { 255.0 } else { 0.0 }));
    let share = |x: u32| 0.15 - (x as f32 + 0.5) * 0.3 / W as f32;
    for x in [0, 1, W / 2, W - 2, W - 1] {
        let own = if x % 2 == 0 { 255.0 } else { 0.0 };
        let want = own + (255.0 - 2.0 * own) * share(x).abs();
        assert!((at(&inset, x) - want).abs() <= 2.0, "column {x}: {} against {want}", at(&inset, x));
    }
}

#[test]
fn a_straight_last_draw_multiplies_the_colour_of_its_effects_by_their_alpha() {
    let gray = RgbaImage::from_pixel(W, H, Rgba([255, 255, 255, 128]));
    let squared = "let t = tap(in.uv); return vec4<f32>(t.rgb, t.a * t.a);";
    let (Some(kept), Some(straight)) = (
        drawn(squared, gray.clone(), json!({ "effect_output": "premultiplied" })),
        drawn(squared, gray, json!({ "effect_output": "straight" })),
    ) else {
        return;
    };
    let at = |s: &Shot| f32::from(s.0.get_pixel(W / 2, H / 2).0[0]);
    let a = 128.0 / 255.0;
    assert!((at(&kept) - 255.0 * a).abs() <= 2.0, "premultiplied: {}", at(&kept));
    assert!((at(&straight) - 255.0 * a * a * a).abs() <= 2.0, "straight: {}", at(&straight));
}
