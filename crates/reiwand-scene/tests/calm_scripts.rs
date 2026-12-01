use reiwand_scene::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

#[test]
fn a_scene_with_scripts_is_drawn_again_when_reduced_motion_changes_and_tells_it() {
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [100, 50] }, "scripts": [{ "path": "main.js" }],
        "layers": [{ "blend_space": "canvas", "id": "dot", "type": "solid", "color": "#ffffff", "size": [10, 10] }] });
    let scene = Scene::load(&reiwand_fill::whole(&text.to_string()), &BTreeMap::new()).unwrap();
    let mut runtime = Runtime::new(Arc::new(scene), Values::new());
    assert!(!runtime.reduced_motion());
    assert!(runtime.set_reduced_motion(true) && runtime.reduced_motion());
    assert!(!runtime.set_reduced_motion(true));
}
