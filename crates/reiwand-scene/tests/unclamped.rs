use reiwand_scene::Scene;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn campfire() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scenes/campfire/scene.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn unclamped(doc: &Value) -> Vec<(String, String)> {
    Scene::load(&doc.to_string(), &BTreeMap::new()).unwrap().unclamped()
}

#[test]
fn a_bound_rate_without_a_clamp_that_shrinks_its_particles_is_named() {
    let mut open = campfire();
    for system in ["flame", "spark"] {
        open["particles"][system]["emitters"][0]["rate"]["clamp"] = Value::Null;
    }
    assert_eq!(unclamped(&open), [("flame".to_owned(), "emitters/0/rate".to_owned())]);
    assert!(unclamped(&campfire()).is_empty(), "the clamped rates of Campfire are named");
}

#[test]
fn a_small_system_bound_without_a_clamp_is_not_named() {
    let mut small = campfire();
    let spark = &mut small["particles"]["spark"];
    spark["emitters"][0]["rate"]["clamp"] = Value::Null;
    spark["capacity"] = json!(500);
    assert!(unclamped(&small).is_empty(), "sparks that keep their size were named: {:?}", unclamped(&small));
}
