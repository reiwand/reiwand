use reiwand_scene::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

fn shown(invert: bool, on: bool) -> bool {
    let child = json!({ "blend_space": "canvas", "id": "dot", "type": "solid", "color": "#ffffff", "size": [10, 10] });
    let group = json!({ "blend_space": "canvas", "id": "g", "type": "group", "layers": [child],
        "visible": { "prop": "flag", "invert": invert } });
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [100, 50] }, "layers": [group] });
    let declared: BTreeMap<String, Property> =
        reiwand_scene::prefill::properties(json!({ "flag": { "type": "bool", "default": false } }));
    let scene = Arc::new(Scene::load(&reiwand_fill::whole(&text.to_string()), &declared).unwrap());
    let mut props = Values::new();
    props.insert("flag".into(), json!(on));
    !Runtime::new(scene, props).frame([0.0, 0.0, 100.0, 50.0], Quality::Q3).draws.is_empty()
}

#[test]
fn invert_flips_a_bool_binding() {
    assert_eq!([shown(false, true), shown(false, false)], [true, false]);
    assert_eq!([shown(true, true), shown(true, false)], [false, true]);
}
