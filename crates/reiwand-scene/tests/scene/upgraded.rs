use super::*;
use serde_json::{Value, json};

fn current() -> Value {
    let mut doc: Value = serde_json::from_str(SAMPLE).unwrap();
    let first = doc["particles"].as_object_mut().unwrap().values_mut().next().unwrap();
    first["init"]["tilt"] =
        json!({ "angle": [[0, 0], [30, 60]], "angle_exponent": 1.0, "spin": [[0, 0], [0, 0]] });
    doc
}

fn before(mut doc: Value) -> Value {
    doc["schema"] = json!(upgrade::FROM);
    for system in doc["particles"].as_object_mut().unwrap().values_mut() {
        system["init"]["tilt"].as_object_mut().map(|t| t.remove("angle_exponent"));
        for force in system["forces"].as_array_mut().into_iter().flatten() {
            if let Some(g) = force.get_mut("gravity") {
                *g = g["plane"].take();
            }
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
