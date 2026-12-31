#[path = "support/whole.rs"]
mod whole;
use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use reiwand_editor::starters::starter;
use serde_json::{Value, json};
use std::fs;

fn read(path: &std::path::Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn a_folder_of_the_previous_format_opens_converted_with_its_unsaved_work() {
    let (root, state) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    let dir = root.path().join("dawn");
    let mut project =
        Project::create(&dir, starter("parallax", "org.example.dawn", "Dawn", "en").unwrap()).unwrap();
    let set = json!({"set": {"pointer": "/scene/canvas/background", "value": "#102030"}});
    project.act(&serde_json::from_value::<Action>(whole::action(&project, set)).unwrap()).unwrap();
    project.persist().unwrap();
    drop(project);

    let mut scene = read(&dir.join("scene.json"));
    scene["schema"] = "reiwand.scene/1".into();
    let old = serde_json::to_string_pretty(&scene).unwrap() + "\n";
    fs::write(dir.join("scene.json"), &old).unwrap();
    let sessions = state.path().join("reiwand/editor");
    let mut session = fs::read_dir(&sessions).unwrap().flatten().map(|e| e.path());
    let session = session.find(|p| p.extension().is_some_and(|e| e == "json")).unwrap();
    let mut saved = read(&session);
    saved["doc"]["scene"]["schema"] = "reiwand.scene/1".into();
    let disk = json!({"manifest": read(&dir.join("manifest.json")), "scene": scene});
    saved["files"] = reiwand_editor::project::stamp(&disk).into();
    fs::write(&session, saved.to_string()).unwrap();

    let mut opened = Project::open(&dir).unwrap();
    assert_eq!(opened.doc["scene"]["schema"], "reiwand.scene/2");
    assert_eq!(
        fs::read_to_string(root.path().canonicalize().unwrap().join("dawn.scene.json.format-1")).unwrap(),
        old
    );
    assert_eq!(read(&dir.join("scene.json"))["schema"], "reiwand.scene/2");
    let (pending, _) = opened.pending.clone().expect("the unsaved work is still offered");
    assert_eq!(pending["scene"]["schema"], "reiwand.scene/2");
    opened.recover(true).unwrap();
    assert_eq!(opened.doc["scene"]["canvas"]["background"], "#102030");
    opened.save().unwrap();
    let again = Project::open(&dir).unwrap();
    assert!(again.pending.is_none() && !again.dirty());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 2, "a second opening converts nothing");
}
