#[path = "support/whole.rs"]
mod whole;
use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use reiwand_editor::inspect::fields_from;
use reiwand_editor::starters::starter;
use serde_json::{Value, json};
use std::fs;

const WGSL: &str = "@fragment fn fs_meter(in: VertexOut) -> @location(0) vec4<f32> {
    return vec4<f32>(table_at(0u, 1u));
}";

fn act(project: &mut Project, action: Value) {
    project.act(&serde_json::from_value::<Action>(whole::action(project, action)).unwrap()).unwrap();
}

#[test]
fn a_table_param_of_a_package_effect_is_shown_as_a_line_and_set_as_a_whole_list() {
    let root = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", root.path().join("state")) };
    let dir = root.path().join("meter");
    let mut project =
        Project::create(&dir, starter("empty", "org.example.meter", "Meter", "en").unwrap()).unwrap();
    let source = root.path().join("source");
    fs::create_dir_all(&source).unwrap();
    let descriptor = json!({ "id": "meter", "name": { "en": "Meter" }, "cost": { "taps": 1 },
        "params": [{ "id": "levels", "type": "table", "prefill": [0, 0, 0] }],
        "passes": [{ "entry": "fs_meter", "inputs": ["previous", "asset:levels"] }] });
    fs::write(source.join("meter.json"), whole::descriptor(&descriptor.to_string())).unwrap();
    fs::write(source.join("meter.wgsl"), WGSL).unwrap();
    act(&mut project, json!({ "import_effect": { "descriptor": source.join("meter.json") } }));
    act(&mut project, json!({"add_layer": {"kind": "solid", "id": "fill"}}));
    let pointer = reiwand_editor::layers::find(&project.doc, "fill").unwrap();
    let value = json!([{ "effect": "meter", "params": { "levels": [0, 0, 0] } }]);
    act(&mut project, json!({"add": {"pointer": format!("{pointer}/effects"), "value": value}}));
    let at = format!("{pointer}/effects/0");
    let fields = fields_from(None, &project.doc, &at, 0.0, &project.effects());
    let levels = fields.iter().find(|f| f.key == "levels").unwrap();
    assert_eq!((levels.widget.as_str(), &levels.default), ("table", &json!([0.0, 0.0, 0.0])));
    act(&mut project, json!({"set": {"pointer": format!("{at}/params/levels"), "value": [0.5, 1, 0.25]}}));
    assert_eq!(project.doc.pointer(&format!("{at}/params/levels")), Some(&json!([0.5, 1, 0.25])));
    let found = reiwand_editor::check::review(&project.doc, Some(&dir));
    assert!(!found.iter().any(|p| !p.warning && p.pointer.contains("/effects")), "{found:?}");
    act(&mut project, json!({"set": {"pointer": format!("{at}/params/levels"), "value": [1, 2]}}));
    let found = reiwand_editor::check::review(&project.doc, Some(&dir));
    assert!(found.iter().any(|p| !p.warning && p.message.contains("levels")), "{found:?}");
}
