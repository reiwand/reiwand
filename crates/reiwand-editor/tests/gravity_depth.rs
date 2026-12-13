use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use serde_json::{Value, json};

fn run(p: &mut Project, action: Value) -> anyhow::Result<()> {
    p.act(&serde_json::from_value::<Action>(action)?).map(drop)
}

#[test]
fn a_gravity_force_takes_a_pull_in_depth_from_an_action_and_shows_it_in_the_inspector() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    unsafe { std::env::set_var("XDG_CACHE_HOME", state.path().join("cache")) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("particles", "org.example.fall", "Fall", "en").unwrap();
    let mut p = Project::create(&root.path().join("fall"), doc).unwrap();
    let system = p.doc["scene"]["particles"].as_object().unwrap().keys().next().unwrap().clone();
    let gravity = json!({ "plane": [0, 40], "depth": 120 });
    run(&mut p, json!({"particles": {"force": {"system": system, "force": {"gravity": gravity}}}})).unwrap();
    let index = p.doc["scene"]["particles"][&system]["forces"].as_array().unwrap().len() - 1;
    let at = format!("/scene/particles/{system}/forces/{index}/gravity");
    assert_eq!(p.doc.pointer(&at), Some(&gravity));
    run(&mut p, json!({"set": {"pointer": format!("{at}/depth"), "value": -300}})).unwrap();
    assert_eq!(p.doc.pointer(&format!("{at}/depth")), Some(&json!(-300)));
    let flat =
        json!({"particles": {"force": {"system": system, "index": index, "force": {"gravity": [0, 40]}}}});
    assert!(run(&mut p, flat).is_err(), "gravity is always written with its depth");
    assert_eq!(p.doc.pointer(&format!("{at}/depth")), Some(&json!(-300)), "a refused force changes nothing");
    let fields =
        reiwand_editor::inspect::fields(&p.doc, &format!("/scene/particles/{system}/forces/{index}"));
    let widget = |key: &str| {
        fields.iter().find(|f| f.pointer == format!("{at}/{key}")).map(|f| (f.widget.clone(), f.bindable))
    };
    assert_eq!(widget("depth"), Some(("number".into(), true)));
    assert_eq!(widget("plane"), Some(("vec2".into(), true)));
    let place = |key: &str| fields.iter().position(|f| f.pointer == format!("{at}/{key}"));
    assert!(place("plane") < place("depth"), "the pull in the plane is listed before the pull in depth");
}
