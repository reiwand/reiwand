use serde_json::Value;

pub const FROM: &str = "reiwand.scene/1";

type Line = fn(&mut Value);

const LINES: &[Line] = &[];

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
