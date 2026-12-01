use crate::SCHEMA;
use serde_json::{Map, Value};

pub const FROM: &str = "reiwand.scene/5";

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
        system.entry("drag_law").or_insert_with(|| Value::from("exponential"));
        if let Some(seen) = system.get_mut("perspective").and_then(Value::as_object_mut) {
            seen.entry("drag").or_insert_with(|| Value::from("plane"));
        }
        let forces = system.get_mut("forces").and_then(Value::as_array_mut).into_iter().flatten();
        for noise in forces.filter_map(|f| f.get_mut("noise_field").and_then(Value::as_object_mut)) {
            noise.entry("sample_depth").or_insert_with(|| Value::from("away"));
        }
    }
    serde_json::to_string_pretty(&doc).map(|t| Some(t + "\n")).map_err(|e| e.to_string())
}
