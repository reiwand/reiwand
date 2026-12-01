use crate::SCHEMA;
use serde_json::{Map, Value};

pub const FROM: &str = "reiwand.scene/8";

pub fn convert(text: &str) -> Result<Option<String>, String> {
    let mut doc: Value =
        serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(text)).map_err(|e| e.to_string())?;
    if doc.get("schema").and_then(Value::as_str) != Some(FROM) {
        return Ok(None);
    }
    doc["schema"] = Value::from(SCHEMA);
    let systems =
        doc.get_mut("particles").and_then(Value::as_object_mut).into_iter().flat_map(Map::values_mut);
    for system in systems.filter_map(Value::as_object_mut) {
        let forces = system.get_mut("forces").and_then(Value::as_array_mut).into_iter().flatten();
        for wave in forces.filter_map(|f| f.get_mut("oscillate")).filter_map(Value::as_object_mut) {
            wave.entry("number").or_insert_with(|| Value::from("force"));
            wave.entry("y").or_insert_with(|| Value::from("quarter_turn"));
            wave.entry("counted_from").or_insert_with(|| Value::from("birth"));
        }
    }
    let assets = doc.get_mut("assets").and_then(Value::as_object_mut).into_iter().flat_map(Map::values_mut);
    for asset in assets.filter_map(Value::as_object_mut) {
        asset.entry("levels").or_insert_with(|| Value::from("built"));
    }
    area(&mut doc);
    serde_json::to_string_pretty(&doc).map(|t| Some(t + "\n")).map_err(|e| e.to_string())
}

fn area(value: &mut Value) {
    match value {
        Value::Array(list) => list.iter_mut().for_each(area),
        Value::Object(map) => {
            map.values_mut().for_each(area);
            let effects = map.get("effects").and_then(Value::as_array).is_some_and(|e| !e.is_empty());
            if effects && map.get("type").is_some_and(Value::is_string) {
                map.entry("effect_area").or_insert_with(|| Value::from("canvas"));
            }
        }
        _ => {}
    }
}
