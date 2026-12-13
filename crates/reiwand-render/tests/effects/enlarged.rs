use super::*;

const LAST: &str = "@fragment fn fs_first(in: VertexOut) -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, fract(in.position.x / 16.0), 0.0, tap(in.uv).a);
}
@fragment fn fs_last(in: VertexOut) -> @location(0) vec4<f32> {
    let column = floor(layer_uv(in.uv).x * frame.resolution.x);
    let c = tap(from_layer(layer_uv(in.uv)));
    return vec4<f32>(column % 2.0, tap(in.uv).g, 0.0, c.a);
}";

fn picture(w: u32, h: u32) -> RgbaImage {
    RgbaImage::from_fn(w, h, |x, y| {
        let v = (x * 37 + y * 91 + x * y * 13) % 256;
        Rgba([v as u8, (v * 3 % 256) as u8, (255 - v) as u8, 255])
    })
}

fn striped(passes: Value, texels: (u32, u32), screen: (u32, u32)) -> Option<(u32, u32)> {
    let json = json!({ "id": "lines", "cost": {}, "params": [], "passes": passes });
    let fx = Fx::new("lines", json!({})).own(json, LAST).input(picture(texels.0, texels.1)).space("srgb");
    let shot = fx.run()?.shot_at(screen);
    let row = |x: u32| shot.0.get_pixel(x, screen.1 / 2).0;
    let pure = (0..screen.0).filter(|&x| row(x)[0] == if x % 2 == 0 { 0 } else { 255 }).count();
    Some((pure as u32, u32::from(row(screen.0 - 1)[1])))
}

#[test]
fn an_enlarged_picture_draws_the_last_pass_once_per_screen_pixel_and_the_others_on_its_texels() {
    let two = json!([{ "entry": "fs_first" }, { "entry": "fs_last" }]);
    let one = json!([{ "entry": "fs_last" }]);
    for (texels, screen) in [((1000, 500), (1250, 625)), ((500, 250), (502, 251)), ((1000, 500), (800, 400))] {
        let Some((pure, _)) = striped(one.clone(), texels, screen) else { return };
        assert_eq!(pure, screen.0, "{texels:?} on {screen:?}, one pass");
        let Some((pure, end)) = striped(two.clone(), texels, screen) else { return };
        assert_eq!(pure, screen.0, "{texels:?} on {screen:?}, two passes");
        let want = (((texels.0 as f32 - 0.5) / 16.0).fract() * 255.0).round() as u32;
        assert!(end.abs_diff(want) <= 3, "{texels:?} on {screen:?}: the pass before ends at {end}, not {want}");
    }
}

fn same(fx: impl Fn(Value) -> Option<Run>, screen: (u32, u32), what: &str) {
    let neutral = json!({ "exposure": 0, "contrast": 1, "saturation": 1, "hue": 0 });
    let effect = json!([{ "effect": "color_adjust", "params": neutral }]);
    let (Some(mut adjusted), Some(mut plain)) = (fx(effect), fx(json!([]))) else { return };
    let (a, b) = (adjusted.shot_at(screen), plain.shot_at(screen));
    let most = a.0.pixels().zip(b.0.pixels()).flat_map(|(p, q)| (0..4).map(move |c| p.0[c].abs_diff(q.0[c]))).max();
    assert!(most <= Some(1), "{what} on {screen:?}: differs by {most:?} from the picture without the effect");
}

#[test]
fn an_enlarged_picture_with_an_effect_keeps_its_blocks_and_its_edge() {
    let part = json!({ "size": [W / 2, H / 2], "transform": { "position": [W / 4 + 1, H / 4 + 1] } });
    for screen in [(80, 40), (176, 88), (200, 100), (90, 45)] {
        same(|chain| Fx::chain(chain).input(picture(W - 1, H - 1)).nearest().run(), screen, "nearest");
        same(|chain| Fx::chain(chain).input(picture(W, H)).run(), screen, "linear");
        same(|chain| Fx::chain(chain).input(picture(W / 2 - 1, H / 2 - 1)).src(part.clone()).nearest().run(), screen, "nearest part");
        same(|chain| Fx::chain(chain).input(picture(W / 2, H / 2)).src(part.clone()).run(), screen, "linear part");
    }
}

#[test]
fn a_picture_enlarged_by_less_than_half_a_percent_follows_the_same_rule() {
    for screen in [(502, 251), (501, 251), (500, 250), (499, 250)] {
        same(|chain| Fx::chain(chain).input(picture(500, 250)).run(), screen, "linear");
        same(|chain| Fx::chain(chain).input(picture(499, 249)).nearest().run(), screen, "nearest");
    }
}

#[test]
fn an_enlarged_picture_keeps_every_column_of_a_texture_its_one_pass_reads_at_the_pass_coordinate() {
    let wgsl = "@fragment fn fs_effect(in: VertexOut) -> @location(0) vec4<f32> {
    let c = tap(from_layer(layer_uv(in.uv)));
    return vec4<f32>(asset_at(aux0, in.uv).rgb, c.a);
}";
    let json = json!({ "id": "fine", "cost": {}, "params": [{ "id": "lines", "type": "texture", "prefill": "" }],
        "passes": [{ "entry": "fs_effect", "inputs": ["previous", "asset:lines"] }] });
    let lines = |w: u32| RgbaImage::from_fn(w, 4, |x, _| Rgba(if x % 2 == 0 { [0, 0, 0, 255] } else { [255; 4] }));
    for (texels, screen) in [((1000, 500), (1250, 625)), ((1000, 500), (800, 400))] {
        let fx = Fx::new("fine", json!({ "lines": "lines" })).own(json.clone(), wgsl);
        let fx = fx.input(picture(texels.0, texels.1)).image("lines", lines(screen.0), false).space("srgb");
        let Some(shot) = fx.run().map(|mut run| run.shot_at(screen)) else { return };
        let kept = (0..screen.0).filter(|&x| shot.0.get_pixel(x, 100).0[0] == if x % 2 == 0 { 0 } else { 255 });
        assert_eq!(kept.count() as u32, screen.0, "{texels:?} on {screen:?}");
    }
}
