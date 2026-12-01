use super::super::Content;
use super::super::SceneSpec;
use super::super::output::Shown;
use super::super::power::Power;
use super::SceneState;
use crate::scenes::ScenePack;
use reiwand_core::Fit;
use reiwand_render::Renderer;
use reiwand_scene::{SCHEMA, Scene, Tier};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn halves() -> Arc<ScenePack> {
    let solid = |id: &str, color: &str, x: f32| json!({ "blend_space": "canvas", "id": id, "type": "solid", "color": color, "size": [32, 16], "transform": { "position": [x, 8] } });
    let timelines = [json!({ "id": "t", "duration": 100, "loop": "repeat" })];
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [64, 16], "background": "#000000", "blend_space": "srgb" },
        "timelines": timelines, "layers": [solid("left", "#ff0000", 16.0), solid("right", "#0000ff", 48.0)] });
    Arc::new(ScenePack::bare(
        Scene::from_json(&crate::whole::scene(&text.to_string())).unwrap(),
        Default::default(),
        Vec::new(),
    ))
}

fn part(pack: &Arc<ScenePack>, span: [f32; 4]) -> SceneState {
    let spec = SceneSpec {
        heard: 1.0,
        values: Default::default(),
        pack: pack.clone(),
        extra: Vec::new(),
        clips: Vec::new(),
        hold: None,
        moving: false,
        quality: None,
        span: Some(span),
        fit: Fit::Fill,
        drafted: false,
    };
    SceneState::new(spec, Power::new(Tier::T3, false, 60))
}

#[test]
fn each_screen_draws_its_own_part_of_one_canvas_on_one_clock() {
    let Ok(renderer) = Renderer::shared() else {
        return assert!(std::env::var_os("REIWAND_REQUIRE_GPU").is_none(), "GPU required");
    };
    let pack = halves();
    let (mut left, mut right) = (part(&pack, [0.0, 0.0, 32.0, 16.0]), part(&pack, [32.0, 0.0, 32.0, 16.0]));
    left.share(None);
    let clock = left.shared.clone();
    right.share(clock);
    assert!(Arc::ptr_eq(left.shared.as_ref().unwrap(), right.shared.as_ref().unwrap()));
    let (power, start) = (Power::new(Tier::T3, false, 60), Instant::now());
    for at in [start, start + Duration::from_millis(250), start + Duration::from_millis(400)] {
        left.render(renderer, ((16, 8), 60), power, &HashMap::new(), true, at).unwrap();
        right.render(renderer, ((16, 8), 60), power, &HashMap::new(), true, at).unwrap();
        assert!((left.time() - right.time()).abs() < 1e-9, "{} {}", left.time(), right.time());
    }
    assert!((left.time() - 0.4).abs() < 1e-6, "{}", left.time());
    let read = |s: &SceneState| renderer.read_image(s.image().unwrap()).unwrap();
    let (l, r) = (read(&left), read(&right));
    let row =
        |i: &image::RgbaImage| (0..i.width()).map(|x| i.get_pixel(x, i.height() / 2).0).collect::<Vec<_>>();
    assert!(l.pixels().all(|p| p.0[0] > 200 && p.0[2] < 40), "{:?} {:?}", l.dimensions(), row(&l));
    assert!(r.pixels().all(|p| p.0[2] > 200 && p.0[0] < 40), "{:?}", r.get_pixel(0, 4));
    let mut late = part(&pack, [16.0, 0.0, 32.0, 16.0]);
    late.share(left.shared.clone());
    assert!((late.time() - left.time()).abs() < 1e-6, "a screen that joins starts at the shared time");
    late.spec.span = None;
    late.share(None);
    assert!(late.shared.is_none());
}

#[test]
fn a_scene_is_placed_with_the_fit_of_its_screen_and_draws_only_on_its_canvas() {
    let Ok(renderer) = Renderer::shared() else {
        return assert!(std::env::var_os("REIWAND_REQUIRE_GPU").is_none(), "GPU required");
    };
    let wide = json!({ "blend_space": "canvas", "id": "wide", "type": "solid", "color": "#ff0000", "size": [256, 64], "transform": { "position": [32, 8] } });
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [64, 16], "background": "#00ff00", "blend_space": "srgb" }, "layers": [wide] });
    let scene = Scene::from_json(&crate::whole::scene(&text.to_string())).unwrap();
    let pack = Arc::new(ScenePack::bare(scene, Default::default(), Vec::new()));
    assert_eq!(pack.scene.canvas.fit, Fit::Fill);
    let shown = |fit, (w, h): (u32, u32)| {
        let mut state = part(&pack, [0.0; 4]);
        (state.spec.span, state.spec.fit) = (None, fit);
        let power = Power::new(Tier::T3, false, 60);
        state.render(renderer, ((w, h), 60), power, &HashMap::new(), true, Instant::now()).unwrap();
        let (content, background) = (Content::Scene(state.spec.clone()), [0, 0, 255]);
        let (image, transition, uv, relief, scene) = (None, None, None, None, Some(state));
        let shown = Shown {
            content,
            fit,
            background,
            image,
            transition,
            uv,
            relief,
            scene,
            tone: Default::default(),
        };
        let players = HashMap::new();
        let layer = shown.layer(&players, 1.0, None, (w, h));
        let (mut target, mut pixels) = (renderer.create_target(w, h).unwrap(), Vec::new());
        renderer.render_layers(&mut target, &[layer], &mut pixels).unwrap();
        let at = |x: u32, y: u32| {
            let i = ((y * w + x) * 4) as usize;
            ["blue", "green", "red"][[0, 1, 2].into_iter().max_by_key(|c| pixels[i + c]).unwrap()]
        };
        [at(0, 0), at(w / 2, h / 2)]
    };
    assert_eq!(shown(Fit::Fill, (16, 16)), ["red", "red"]);
    let bars = "the bars show the canvas background and nothing of the scene past its canvas";
    assert_eq!(shown(Fit::Fit, (16, 16)), ["green", "red"], "{bars}");
    assert_eq!(shown(Fit::Center, (16, 32)), ["green", "red"], "{bars}");
}
