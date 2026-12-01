use super::*;
use crate::scenes::ScenePack;
use reiwand_scene::{SCHEMA, Scene, Tier};
use serde_json::json;
use std::sync::Arc;

fn slowed(lights: bool) -> (Quality, &'static str) {
    let fade = json!({ "blend_space": "canvas", "id": "fade", "type": "solid", "color": "#ffffff",
        "opacity": { "timeline": "fade", "keys": [[0, 0], [1, 1]] } });
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [64, 36] }, "layers": [fade],
        "timelines": [{ "id": "fade", "duration": 1.0, "loop": "repeat" }] });
    let pack = Arc::new(ScenePack::bare(
        Scene::from_json(&crate::whole::scene(&text.to_string())).unwrap(),
        Default::default(),
        Vec::new(),
    ));
    let (values, extra, clips) = (pack.props.values(&[]), Vec::new(), Vec::new());
    let spec = SceneSpec {
        values,
        pack,
        extra,
        clips,
        hold: None,
        moving: true,
        quality: None,
        span: None,
        fit: reiwand_core::Fit::Fill,
        drafted: false,
        heard: 1.0,
    };
    let mains = Power::new(Tier::T3, false, 0);
    let mut state = SceneState::new(spec, mains);
    state.lights = lights;
    let start = Instant::now();
    for sample in 1..=300 {
        state.judge((sample, 50.0), mains, 60, start + Duration::from_millis(16 * sample));
    }
    (state.level(mains), state.quality().verdict)
}

#[test]
fn slow_frames_drawn_only_for_the_covered_lights_never_count() {
    assert_eq!(slowed(false), (Quality::Q3, "lower"), "slow frames on screen were not measured");
    assert_eq!(slowed(true), (Quality::Q3, "measuring"), "covered frames for the lights were measured");
}
