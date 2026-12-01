use reiwand_scene::*;
use serde_json::json;
use std::collections::BTreeMap;

fn scene(invert: bool) -> Scene {
    let label = json!({ "blend_space": "canvas", "id": "label", "type": "text",
        "text": { "prop": "name", "invert": invert } });
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [100, 50] }, "layers": [label] });
    let declared: BTreeMap<String, Property> =
        reiwand_scene::prefill::properties(json!({ "name": { "type": "text", "default": "Hi" } }));
    Scene::load(&reiwand_fill::whole(&text.to_string()), &declared).unwrap()
}

#[test]
fn invert_on_a_text_binding_loads_and_leaves_a_note_naming_it() {
    assert_eq!(
        scene(true).notes(),
        ["/layers/0/text/invert: `invert` does nothing on a text value, so it is left out"]
    );
    assert!(scene(false).notes().is_empty());
}
