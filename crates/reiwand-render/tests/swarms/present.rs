use super::*;
use image::{Rgba, RgbaImage};
use reiwand_scene::Tier;

const WIDE: (u32, u32) = (640, 360);

fn ribbon(look: &str) -> Value {
    json!({ "capacity": 3, "seed": 0,
        "emitters": [{ "shape": { "point": [100, 180] }, "bursts": [{ "count": 1 }] }],
        "init": { "life": [2, 2], "speed": [0, 0], "size": [40, 40], "velocity": [[300, 0], [300, 0]],
            "color": ["#ffffff", "#ffffff"] },
        "render": { "texture": "p", "cutout": [0, 1, 0],
            "size_over_life": [[0, 1], [1, 0.25]], "color_over_life": [[0, "#ff0000"], [1, "#0000ff"]],
            "trail": { "length": 31, "width": 1, "segments": 10, "subdivide": 1, "textured": true, "look": look } } })
}

fn drawn(r: &Renderer, look: &str, gpu: bool) -> Option<Vec<u8>> {
    let canvas = json!({ "size": [WIDE.0, WIDE.1], "background": "#000000", "blend_space": "srgb" });
    let layers = json!([{ "id": "strip", "type": "particles", "system": "strip" }]);
    let text = json!({ "schema": SCHEMA, "canvas": canvas, "layers": layers,
        "particles": { "strip": ribbon(look) }, "assets": { "p": { "path": "p.png" } } });
    let scene = Scene::load(&crate::gpu::whole(&text.to_string()), &BTreeMap::new()).unwrap();
    let white = Pixels::new(RgbaImage::from_pixel(64, 16, Rgba([255; 4])));
    let assets = SceneAssets { images: [("p".to_string(), white)].into(), ..Default::default() };
    let mut view = r.scene_view(&scene, &assets, &Values::new()).unwrap();
    if !view.set_gpu_particles(r, gpu) {
        return None;
    }
    view.set_particle_trails(r, Tier::T3);
    let mut runtime = Runtime::new(Arc::new(scene), Values::new());
    let mut image = None;
    for k in 0..=60 {
        runtime.advance(if k == 0 { 0.0 } else { 1.0 / 60.0 });
        let frame = runtime.frame(view.view(WIDE), Quality::Q3);
        image = Some(r.render_scene(&mut view, &runtime, &frame, WIDE, Quality::Q3, &[]).unwrap());
    }
    let (mut target, mut pixels) = (r.create_target(WIDE.0, WIDE.1).unwrap(), Vec::new());
    let layer = Layer {
        image,
        fit: Fit::Stretch,
        background: [0; 3],
        opacity: 1.0,
        uv: None,
        relief: None,
        flip: [false; 2],
        grade: None,
    };
    r.render_layers(&mut target, &[layer], &mut pixels).unwrap();
    Some(pixels)
}

fn column(pixels: &[u8], x: u32) -> (f32, u32) {
    let px = |y: u32| {
        let i = ((y * WIDE.0 + x) * 4) as usize;
        [f32::from(pixels[i + 2]), f32::from(pixels[i])]
    };
    let lit = (0..WIDE.1).map(px).filter(|[r, b]| r + b > 8.0).count();
    let [red, blue] = px(WIDE.1 / 2);
    (blue / (red + blue).max(1.0), lit as u32)
}

fn ends(pixels: &[u8]) -> [(f32, u32); 2] {
    let lit: Vec<u32> = (0..WIDE.0).filter(|x| column(pixels, *x).1 > 0).collect();
    let (tail, head) = (lit[0] as f32, lit[lit.len() - 1] as f32);
    [column(pixels, head as u32 - 2), column(pixels, (head - 0.75 * (head - tail)) as u32)]
}

#[test]
fn a_present_trail_takes_the_color_and_size_the_particle_has_now() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let Some(kept) = drawn(r, "kept", gpu) else { return };
        let now = drawn(r, "present", gpu).unwrap();
        let ([head, back], [fore, aft]) = (ends(&kept), ends(&now));
        eprintln!("gpu {gpu}: kept {head:?} {back:?} present {fore:?} {aft:?}");
        assert!((head.0 - 0.5).abs() < 0.01 && (back.0 - 0.304).abs() < 0.01, "gpu {gpu}: {head:?} {back:?}");
        assert!(back.1 >= head.1 + 4, "gpu {gpu}: {head:?} {back:?}");
        assert!((fore.0 - 0.5).abs() < 0.005 && (aft.0 - 0.5).abs() < 0.005, "gpu {gpu}: {fore:?} {aft:?}");
        assert!(fore.1 == 25 && aft.1 == 25, "gpu {gpu}: {fore:?} {aft:?}");
    }
}
