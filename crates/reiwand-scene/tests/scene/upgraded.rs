use super::*;
use serde_json::{Value, json};

fn current() -> Value {
    let mut doc: Value = serde_json::from_str(SAMPLE).unwrap();
    let systems = doc["particles"].as_object_mut().unwrap();
    let first = systems.values_mut().next().unwrap();
    first["perspective"] = json!({ "focal": 500, "near": 1, "drag": "plane" });
    let noise = json!({ "strength": { "min": 10, "max": 40 }, "phase": { "min": 0, "max": 100 }, "scale": 0.01,
        "drift": 5, "mask": [1, 1, 0], "sample_y": "down", "sample_depth": "away" });
    first["forces"].as_array_mut().unwrap().push(json!({ "noise_field": noise }));
    doc
}

fn before(mut doc: Value) -> Value {
    doc["schema"] = json!(upgrade::FROM);
    for system in doc["particles"].as_object_mut().unwrap().values_mut() {
        system.as_object_mut().unwrap().remove("drag_law");
        if let Some(seen) = system["perspective"].as_object_mut() {
            seen.remove("drag");
        }
        for force in system["forces"].as_array_mut().into_iter().flatten() {
            force.get_mut("noise_field").and_then(Value::as_object_mut).map(|n| n.remove("sample_depth"));
        }
    }
    doc
}

#[test]
fn a_scene_of_the_previous_format_is_written_with_the_words_of_how_it_ran() {
    let now = current();
    let old = before(now.clone()).to_string();
    let text = upgrade::convert(&old).unwrap().expect("a scene of the previous format is converted");
    let read: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(read, now);
    Scene::from_json(&reiwand_fill::whole(&text)).unwrap();
    assert_eq!(upgrade::convert(&text).unwrap(), None, "a second run changes nothing");
}

#[test]
fn only_the_previous_format_is_converted() {
    let mut older = before(current());
    older["schema"] = json!("reiwand.scene/4");
    assert_eq!(upgrade::convert(&older.to_string()).unwrap(), None);
    assert!(upgrade::convert("{ not json").is_err());
}
