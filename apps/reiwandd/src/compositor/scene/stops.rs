#[path = "stops/scripted.rs"]
mod scripted;

use super::*;
use crate::scenes::ScenePack;
use reiwand_core::QualityChoice;
use reiwand_scene::{SCHEMA, Scene, Tier};
use serde_json::json;
use std::sync::Arc;

fn heavy() -> SceneSpec {
    let blur = |i: usize| json!({ "blend_space": "canvas", "id": format!("b{i}"), "type": "adjustment", "effects": [{ "effect": "blur", "params": { "radius": 30 } }] });
    let layers: Vec<_> = (0..120).map(blur).collect();
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [960, 540] }, "clock": { "poster_time": 2.0 }, "layers": layers });
    let scene = Scene::from_json(&crate::whole::scene(&text.to_string())).unwrap();
    let pack = Arc::new(ScenePack::bare(scene, Default::default(), Vec::new()));
    let (values, extra, clips) = (pack.props.values(&[]), Vec::new(), Vec::new());
    SceneSpec {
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
    }
}

#[test]
fn no_quality_mode_freezes_a_scene_too_heavy_for_the_device() {
    let auto = Power::new(Tier::T0, true, 60);
    let mut state = SceneState::new(heavy(), auto);
    assert!(!state.still && state.runtime.time() == 0.0, "automatic froze the heavy scene at its poster");
    assert_eq!(state.needs(state.quality), state.uses, "automatic did not play the heavy scene");
    state.level(auto);
    let level = state.quality();
    assert_eq!((level.reason, level.automatic, level.cost), ("battery", "", 0.0));
    for choice in ["q0", "q2"] {
        let chosen = Power { choice: QualityChoice::parse(choice).unwrap(), saver: true, ..auto };
        let mut state = SceneState::new(heavy(), chosen);
        assert!(!state.still && state.needs(state.quality) == state.uses, "{choice} froze the scene");
        state.level(chosen);
        let level = state.quality();
        assert_eq!((level.reason, level.automatic), ("user", "heavy"), "{choice}");
        assert!(level.cost > level.budget && level.budget == Tier::T0.budget(), "{choice}");
        state.level(auto);
        assert!(!state.still && state.quality().automatic.is_empty(), "switching to automatic stopped it");
    }
    let own = SceneSpec { quality: Some(QualityChoice::Fixed(1)), ..heavy() };
    let mut state = SceneState::new(own, auto);
    state.level(auto);
    assert!(!state.still && state.quality().quality == "q1", "the own level of the output was not kept");
}

fn light() -> SceneSpec {
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [960, 540] }, "layers": [] });
    let pack = Arc::new(ScenePack::bare(
        Scene::from_json(&crate::whole::scene(&text.to_string())).unwrap(),
        Default::default(),
        Vec::new(),
    ));
    let (values, extra, clips) = (pack.props.values(&[]), Vec::new(), Vec::new());
    SceneSpec {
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
    }
}

#[test]
fn a_preview_on_battery_reaches_the_level_the_daemon_gives_a_scene_on_battery() {
    let mains = Power::new(Tier::T3, false, 60);
    let on = |battery: bool| {
        let mut spec = light();
        let pack = ScenePack { battery, ..Arc::into_inner(spec.pack).unwrap() };
        spec.pack = Arc::new(pack);
        let mut state = SceneState::new(spec, mains);
        state.level(mains);
        state.quality().quality
    };
    let real = Power::new(Tier::T3, true, 60);
    let mut state = SceneState::new(light(), real);
    state.level(real);
    assert_eq!(on(true), state.quality().quality, "the preview and the real battery differ");
    assert_eq!((on(false), on(true)), ("q3", "q2"));
}
