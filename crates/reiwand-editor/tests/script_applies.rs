#[path = "support/whole.rs"]
mod whole;
use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use reiwand_editor::inspect::fields_from;
use reiwand_editor::starters::starter;
use serde_json::{Value, json};

fn act(project: &mut Project, action: Value) {
    project.act(&serde_json::from_value::<Action>(whole::action(project, action)).unwrap()).unwrap();
}

#[test]
fn an_imported_script_applies_on_the_next_frame_until_it_is_set_to_the_same_frame() {
    let root = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", root.path().join("state")) };
    let dir = root.path().join("timed");
    let mut project =
        Project::create(&dir, starter("empty", "org.example.timed", "Timed", "en").unwrap()).unwrap();
    let file = root.path().join("tick.js");
    std::fs::write(&file, "export function update() {}\n").unwrap();
    act(&mut project, json!({"import_script": {"file": file}}));
    assert_eq!(project.doc.pointer("/scene/scripts/0/applies"), Some(&json!("next_frame")));
    let fields = fields_from(None, &project.doc, "/scene/scripts/0", 0.0, &project.effects());
    let applies = fields.iter().find(|f| f.key == "applies").unwrap();
    assert_eq!(applies.options, vec![json!("next_frame"), json!("same_frame")]);
    act(&mut project, json!({"set": {"pointer": "/scene/scripts/0/applies", "value": "same_frame"}}));
    assert_eq!(project.doc.pointer("/scene/scripts/0/applies"), Some(&json!("same_frame")));
    let listed = reiwand_editor::scripts::listing(&dir, &project.doc);
    assert_eq!(listed["scripts"][0]["applies"], json!("same_frame"), "the script row reads it");
    let found = reiwand_editor::check::review(&project.doc, Some(&dir));
    assert!(found.iter().all(|p| p.warning), "{found:?}");
}
