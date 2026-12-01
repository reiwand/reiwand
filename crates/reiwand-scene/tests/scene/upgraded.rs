use super::*;
use serde_json::{Value, json};

fn current() -> Value {
    let mut doc: Value = serde_json::from_str(SAMPLE).unwrap();
    let first = doc["particles"].as_object_mut().unwrap().values_mut().next().unwrap();
    let wave = json!({ "what": "position", "from": "top", "freq": [1, 2], "scale": [0, 4], "phase": [0, 1],
        "mask": [1, 1], "number": "force", "y": "quarter_turn", "counted_from": "birth" });
    first["forces"].as_array_mut().unwrap().push(json!({ "oscillate": wave }));
    doc
}

fn before(mut doc: Value) -> Value {
    doc["schema"] = json!(upgrade::FROM);
    let assets = doc["assets"].as_object_mut().unwrap().values_mut();
    assets.for_each(|a| drop(a.as_object_mut().unwrap().remove("levels")));
    for system in doc["particles"].as_object_mut().unwrap().values_mut() {
        for force in system["forces"].as_array_mut().into_iter().flatten() {
            if let Some(o) = force.get_mut("oscillate").and_then(Value::as_object_mut) {
                ["number", "y", "counted_from"].iter().for_each(|k| drop(o.remove(*k)));
            }
        }
    }
    for layer in doc["layers"].as_array_mut().into_iter().flatten() {
        assert!(layer.as_object_mut().unwrap().remove("effect_area").is_none_or(|w| w == "canvas"));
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
