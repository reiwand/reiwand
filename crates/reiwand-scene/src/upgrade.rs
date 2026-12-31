use serde_json::Value;

pub const FROM: &str = "reiwand.scene/1";

type Line = fn(&mut Value);

const LINES: &[Line] = &[trail_look, rope_order];

fn renders(scene: &mut Value) -> impl Iterator<Item = &mut Value> {
    let systems = scene.get_mut("particles").and_then(Value::as_object_mut);
    systems.into_iter().flatten().filter_map(|(_, s)| s.get_mut("render"))
}

fn trail_look(scene: &mut Value) {
    for trail in renders(scene).filter_map(|r| r.get_mut("trail")).filter(|t| t.is_object()) {
        trail["look"] = "kept".into();
    }
}

fn rope_order(scene: &mut Value) {
    for rope in renders(scene).filter_map(|r| r.get_mut("rope")).filter(|t| t.is_object()) {
        rope["uv_by"] = "order".into();
    }
}

pub fn upgrade(scene: &mut Value) -> bool {
    if scene.get("schema").and_then(Value::as_str) != Some(FROM) {
        return false;
    }
    LINES.iter().for_each(|line| line(scene));
    scene["schema"] = Value::from(crate::SCHEMA);
    true
}

pub fn upgraded(old: &str) -> Option<String> {
    let mut scene: Value =
        old.contains(FROM).then(|| serde_json::from_str(old.trim_start_matches('\u{feff}')).ok())??;
    let fresh = upgrade(&mut scene).then(|| serde_json::to_string_pretty(&scene));
    fresh?.ok().map(|text| text + "\n")
}
