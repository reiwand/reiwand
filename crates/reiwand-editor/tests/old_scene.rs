#[path = "support/whole.rs"]
mod whole;
use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use reiwand_editor::check::check;
use serde_json::{Value, json};
use std::fs;

fn strip(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.remove("prewarm_each");
            map.values_mut().for_each(strip);
        }
        Value::Array(items) => items.iter_mut().for_each(strip),
        _ => {}
    }
}

fn older(dir: &std::path::Path) -> String {
    let example = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/authoring/examples/advanced-particles");
    fs::create_dir_all(dir).unwrap();
    fs::copy(format!("{example}/manifest.json"), dir.join("manifest.json")).unwrap();
    let mut scene: Value =
        serde_json::from_str(&fs::read_to_string(format!("{example}/scene.json")).unwrap()).unwrap();
    scene["schema"] = "reiwand.scene/4".into();
    strip(&mut scene);
    let text = serde_json::to_string_pretty(&scene).unwrap();
    fs::write(dir.join("scene.json"), &text).unwrap();
    text
}

#[test]
fn a_scene_of_an_older_schema_says_so_in_plain_words_and_is_never_saved() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("old");
    let text = older(&dir);
    let mut project = Project::open(&dir).unwrap();
    let found: Vec<(String, bool, String)> =
        check(&project.doc).into_iter().map(|p| (p.pointer, p.warning, p.message)).collect();
    let plain = "This version of Reiwand cannot read this scene: it was made for an older version (reiwand.scene/4). \
        To use it again, write in its file the fields that reiwand.scene/9 adds and build the package again";
    assert_eq!(found, [("/scene".to_string(), false, plain.to_string())]);
    let set = json!({"set": {"pointer": "/scene/canvas/background", "value": "#102030"}});
    project.act(&serde_json::from_value::<Action>(whole::action(&project, set)).unwrap()).unwrap();
    let refused = project.save().unwrap_err().to_string();
    assert!(refused.contains("is not saved") && refused.contains("reiwand.scene/4"), "{refused}");
    assert_eq!(fs::read_to_string(dir.join("scene.json")).unwrap(), text, "the file is left as it was");
    assert!(!text.contains("prewarm_each"));
}

#[test]
fn a_scene_of_the_previous_schema_is_converted_when_it_opens_and_its_file_kept_beside_the_folder() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("previous");
    older(&dir);
    let example = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/authoring/examples/particles");
    fs::copy(format!("{example}/manifest.json"), dir.join("manifest.json")).unwrap();
    let current: Value =
        serde_json::from_str(&fs::read_to_string(format!("{example}/scene.json")).unwrap()).unwrap();
    let mut scene = current.clone();
    scene["schema"] = "reiwand.scene/8".into();
    for s in scene["particles"].as_object_mut().unwrap().values_mut() {
        for o in s["forces"].as_array_mut().into_iter().flatten().filter_map(|f| f.get_mut("oscillate")) {
            ["number", "y", "counted_from"].iter().for_each(|k| drop(o.as_object_mut().unwrap().remove(*k)));
        }
    }
    let text = serde_json::to_string_pretty(&scene).unwrap();
    fs::write(dir.join("scene.json"), &text).unwrap();
    let project = Project::open(&dir).unwrap();
    assert!(check(&project.doc).is_empty(), "{:?}", check(&project.doc));
    let written: Value = serde_json::from_str(&fs::read_to_string(dir.join("scene.json")).unwrap()).unwrap();
    assert_eq!(written, current);
    assert_eq!(fs::read_to_string(reiwand_editor::upgrade::backup_of(&dir)).unwrap(), text);
}
