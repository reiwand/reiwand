use crate::SCHEMA;
use serde_json::{Map, Value, json};

pub const FROM: &str = "reiwand.scene/6";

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
        let tilt = system.get_mut("init").and_then(|i| i.get_mut("tilt")).and_then(Value::as_object_mut);
        if let Some(tilt) = tilt {
            tilt.entry("angle_exponent").or_insert_with(|| Value::from(1.0));
        }
        let forces = system.get_mut("forces").and_then(Value::as_array_mut).into_iter().flatten();
        for gravity in forces.filter_map(|f| f.get_mut("gravity")) {
            *gravity = json!({ "plane": gravity.take(), "depth": 0 });
        }
    }
    serde_json::to_string_pretty(&doc).map(|t| Some(t + "\n")).map_err(|e| e.to_string())
}
