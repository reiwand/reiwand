use crate::ops::Op;
use serde_json::{Value, json};

pub(crate) const EFFECT_WORDS: [(&str, &str); 5] = [
    ("effect_density", "screen"),
    ("effect_edge", "exact"),
    ("effect_output", "premultiplied"),
    ("effect_plane", "screen"),
    ("effect_area", "canvas"),
];

pub(crate) fn words_of(kind: Option<&Value>) -> impl Iterator<Item = (&'static str, &'static str)> {
    let text = (kind.and_then(Value::as_str) == Some("text")).then_some(("effect_input", "premultiplied"));
    EFFECT_WORDS.into_iter().chain(text)
}

pub(crate) fn fill(value: &mut Value) {
    match value {
        Value::Array(list) => list.iter_mut().for_each(fill),
        Value::Object(map) => {
            map.values_mut().for_each(fill);
            let effects = map.get("effects").and_then(Value::as_array).is_some_and(|e| !e.is_empty());
            if effects && map.get("type").is_some_and(Value::is_string) {
                let kind = map.get("type").cloned();
                for (key, word) in words_of(kind.as_ref()) {
                    if map.get(key).is_none_or(Value::is_null) {
                        map.insert(key.into(), json!(word));
                    }
                }
            }
            let keyed = map.get("keys").is_some_and(Value::is_array)
                && map.get("timeline").is_none_or(Value::is_null)
                && map.get("loop").is_none_or(Value::is_null);
            if keyed {
                map.insert("loop".into(), json!("once"));
            }
            let indexed = map.get("audio").is_some_and(|a| a.is_u64() || a.is_array());
            if indexed && map.get("of").is_some_and(Value::is_null) {
                map.insert("of".into(), reiwand_scene::prefill::offer("audio", "", json!({}))["of"].clone());
            }
        }
        _ => {}
    }
}

fn solid(value: &Value) -> bool {
    match value {
        Value::Array(list) => list.iter().any(solid),
        Value::Object(map) => {
            let kind = map.get("type").and_then(Value::as_str);
            matches!(kind, Some("mesh" | "model"))
                || (kind == Some("group") && map.get("space").and_then(Value::as_str) == Some("3d"))
                || map.values().any(solid)
        }
        _ => false,
    }
}

fn written(op: &Op) -> Option<(&str, &Value)> {
    match op {
        Op::Add { path, value } | Op::Replace { path, value } => Some((path.as_str(), value)),
        _ => None,
    }
}

fn space_3d(op: &Op) -> bool {
    written(op).is_some_and(|(path, value)| path.ends_with("/space") && value == "3d")
}

fn clears(op: &Op) -> bool {
    match op {
        Op::Remove { path } => path == "/scene/camera3d",
        other => written(other).is_some_and(|(path, value)| path == "/scene/camera3d" && !value.is_object()),
    }
}

pub(crate) fn camera(doc: &Value, ops: &[Op]) -> Option<Value> {
    let scene = doc.pointer("/scene")?;
    let has = doc.pointer("/scene/camera3d").is_some_and(Value::is_object);
    let sets =
        ops.iter().filter_map(written).any(|(path, value)| path == "/scene/camera3d" && value.is_object());
    let places = ops.iter().any(space_3d)
        || ops
            .iter()
            .filter_map(written)
            .any(|(path, value)| path.starts_with("/scene") && path != "/scene/camera3d" && solid(value));
    let cleared = ops.iter().any(clears) && solid(scene);
    ((places && !has || cleared) && !sets).then(crate::stage3d::camera_suggested)
}

pub(crate) fn effect_words(doc: &Value, ops: &[Op]) -> Vec<Op> {
    let mut more: Vec<Op> = Vec::new();
    for (path, value) in ops.iter().filter_map(written) {
        let Some(at) = path.find("/effects").map(|k| &path[..k]) else { continue };
        let rest = &path[at.len() + "/effects".len()..];
        let adds = rest.is_empty() && value.as_array().is_some_and(|e| !e.is_empty())
            || rest.strip_prefix('/').is_some_and(|i| i == "-" || i.parse::<usize>().is_ok());
        let Some(layer) = doc.pointer(at).filter(|l| adds && l.get("type").is_some_and(Value::is_string))
        else {
            continue;
        };
        for (key, word) in words_of(layer.get("type")) {
            let path = format!("{at}/{key}");
            let given = ops.iter().chain(&more).filter_map(written).any(|(p, _)| *p == path);
            if layer.get(key).is_none_or(Value::is_null) && !given {
                more.push(Op::Add { path, value: json!(word) });
            }
        }
    }
    more
}
