use super::fields::{agree, both, system};
use super::*;

#[test]
fn a_child_warmed_under_a_cold_root_agrees_on_both_paths() {
    let Some(r) = renderer() else { return };
    let field = json!({ "box": { "from": [10, 10], "to": [150, 70] } });
    let mut root = system(
        field.clone(),
        json!({}),
        json!({ "capacity": 8, "children": [{ "system": "kid", "on": "static" }] }),
    );
    root["emitters"][0]["rate"] = json!(0);
    let kid = system(field, json!({}), json!({ "prewarm": 1, "capacity": 64 }));
    let systems = json!({ "s": root, "kid": kid });
    let layers = json!([{ "blend_space": "canvas", "id": "p", "type": "particles", "system": "s" }]);
    let Some(found) = both(r, &systems, &layers, 1) else { return };
    agree("a warmed child", &found, 0.05);
    assert!(found[0].len() >= 60, "the child is warm in the first frame: {}", found[0].len());
}
