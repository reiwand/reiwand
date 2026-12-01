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
fn a_root_listen_offers_its_analysis_and_blocks_take_only_absolute_amplitude() {
    let root = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", root.path().join("state")) };
    let dir = root.path().join("heard");
    let mut project =
        Project::create(&dir, starter("empty", "org.example.heard", "Heard", "en").unwrap()).unwrap();
    let listen = json!({ "kind": "absolute", "unit": "amplitude", "channel": "left", "analysis": "bands" });
    act(&mut project, json!({"add": {"pointer": "/scene/listens", "value": [listen]}}));
    let fields = fields_from(None, &project.doc, "/scene/listens/0", 0.0, &project.effects());
    let analysis = fields.iter().find(|f| f.key == "analysis").unwrap();
    assert_eq!(analysis.options, vec![json!("bands"), json!("blocks")]);
    act(&mut project, json!({"set": {"pointer": "/scene/listens/0/analysis", "value": "blocks"}}));
    assert_eq!(project.doc.pointer("/scene/listens/0/analysis"), Some(&json!("blocks")));
    let found = reiwand_editor::check::review(&project.doc, Some(&dir));
    assert!(found.iter().all(|p| p.warning), "{found:?}");
    act(&mut project, json!({"set": {"pointer": "/scene/listens/0/unit", "value": "db"}}));
    let found = reiwand_editor::check::review(&project.doc, Some(&dir));
    assert!(found.iter().any(|p| !p.warning && p.pointer.ends_with("/listens/0/unit")), "{found:?}");
}
