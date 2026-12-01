use super::super::super::scripts::Scripts;
use super::*;
use reiwand_render::Renderer;
use std::time::Instant;

fn lit(hold: Option<f64>) -> SceneSpec {
    let spec = SceneSpec { hold, ..heavy() };
    let mut doc = serde_json::to_value(&spec.pack.scene).unwrap();
    let lamp = json!({ "blend_space": "canvas", "id": "lamp", "type": "solid",
        "color": { "script": "scripts/lamp.js", "invert": false } });
    doc["layers"].as_array_mut().unwrap().push(lamp);
    doc["scripts"] = json!([{ "path": "scripts/lamp.js", "events": ["update"], "uses": [] }]);
    let scene = Scene::from_json(&crate::whole::scene(&doc.to_string())).unwrap();
    let mut pack = ScenePack::bare(scene, Default::default(), Vec::new());
    pack.scripts = vec![("scripts/lamp.js".into(), "export function update() { return [0, 1, 0]; }".into())];
    SceneSpec { pack: Arc::new(pack), ..spec }
}

#[test]
fn a_scene_that_leaves_still_runs_its_scripts() {
    let auto = Power::new(Tier::T0, true, 60);
    let (mut state, mut scripts) = (SceneState::new(lit(Some(2.0)), auto), Scripts::default());
    state.link(&mut scripts, "DP-1");
    assert!(state.still, "the held scene did not start still");
    state.update(lit(None));
    assert!(!state.still && state.host.is_some(), "the scripts were not linked once the scene left still");
}

#[test]
fn a_still_scene_waits_for_its_scripts_before_it_rests() {
    let renderer = match Renderer::shared() {
        Ok(renderer) => renderer,
        Err(e) => return assert!(std::env::var_os("REIWAND_REQUIRE_GPU").is_none(), "GPU required: {e}"),
    };
    let auto = Power::new(Tier::T0, true, 60);
    let (mut state, mut scripts) = (SceneState::new(lit(Some(2.0)), auto), Scripts::default());
    state.link(&mut scripts, "DP-1");
    assert!(state.host.is_some(), "the still scene did not link its scripts");
    let players = std::collections::HashMap::new();
    state.render(renderer, ((16, 9), 60), auto, &players, true, Instant::now()).unwrap();
    assert!(state.still && state.due.is_some(), "the still scene rested before its scripts answered");
    state.answered = true;
    state.render(renderer, ((16, 9), 60), auto, &players, true, Instant::now()).unwrap();
    assert!(state.due.is_none() && state.runtime.time() == 2.0, "the still scene kept moving");
}
