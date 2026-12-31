use super::super::SceneInput;
use super::*;
use crate::scenes::ScenePack;
use reiwand_scene::{Scene, Tier};
use reiwand_script::Mode;
use std::sync::Arc;

#[test]
fn a_script_is_asked_with_the_clock_and_the_pointer_of_the_frame_to_draw() {
    let text = r##"{ "schema": "reiwand.scene/2", "canvas": { "size": [160, 90] },
      "layers": [{ "id": "back", "type": "solid", "color": "#203040", "size": [160, 90] }] }"##;
    let scene = Scene::from_json(&crate::whole::scene(text)).unwrap();
    let pack = Arc::new(ScenePack::bare(scene, Default::default(), Vec::new()));
    let spec = SceneSpec {
        values: Default::default(),
        pack,
        extra: Vec::new(),
        clips: Vec::new(),
        hold: None,
        drafted: false,
        heard: 1.0,
        moving: false,
        quality: None,
        span: None,
        fit: reiwand_core::Fit::Fill,
    };
    let (mut state, start) = (SceneState::new(spec, Power::new(Tier::T3, false, 0)), Instant::now());
    let at = |ms: u64| start + Duration::from_millis(ms);
    let shown = ((320, 180), true);
    state.ask(("DP-1", Mode::Wallpaper), shown, at(0));
    let pointer = PointerState { pos: Some([0.25, 0.5]), inside: true, ..PointerState::default() };
    state.input(SceneInput::Pointer(String::new(), pointer, Vec::new(), [true; 2]));
    state.ask(("DP-1", Mode::Wallpaper), shown, at(500));
    assert!((state.runtime.time() - 0.5).abs() < 1e-6, "asked at {} s", state.runtime.time());
    assert_eq!(state.runtime.pointer().pos, Some([0.25, 0.5]), "asked with the pointer of the frame before");
    state.arrive(shown.0, shown.1, at(500));
    assert!((state.runtime.time() - 0.5).abs() < 1e-6, "drawing the same instant moved the clock again");
}
