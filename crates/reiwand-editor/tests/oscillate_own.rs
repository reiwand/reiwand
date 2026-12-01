use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use serde_json::{Value, json};

fn run(p: &mut Project, action: Value) -> anyhow::Result<()> {
    p.act(&serde_json::from_value::<Action>(action)?).map(drop)
}

#[test]
fn a_sway_takes_the_own_number_a_y_lead_and_its_first_step_from_an_action_and_the_inspector() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    unsafe { std::env::set_var("XDG_CACHE_HOME", state.path().join("cache")) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("particles", "org.example.sway", "Sway", "en").unwrap();
    let mut p = Project::create(&root.path().join("sway"), doc).unwrap();
    let system = p.doc["scene"]["particles"].as_object().unwrap().keys().next().unwrap().clone();
    let wave = json!({ "what": "position", "from": "top", "freq": [0.16, 0.48], "scale": [0, 400],
        "phase": [0, 39.5], "mask": [1, 1], "random": "shared", "number": "particle",
        "y": { "lead": 6.5 }, "counted_from": "one_step_before_birth" });
    run(&mut p, json!({"particles": {"force": {"system": system, "force": {"oscillate": wave}}}})).unwrap();
    let index = p.doc["scene"]["particles"][&system]["forces"].as_array().unwrap().len() - 1;
    let at = format!("/scene/particles/{system}/forces/{index}/oscillate");
    assert_eq!(p.doc.pointer(&at), Some(&wave));
    run(&mut p, json!({"set": {"pointer": format!("{at}/y/lead"), "value": 2}})).unwrap();
    run(&mut p, json!({"set": {"pointer": format!("{at}/y"), "value": "quarter_turn"}})).unwrap();
    run(&mut p, json!({"set": {"pointer": format!("{at}/counted_from"), "value": "birth"}})).unwrap();
    assert_eq!(p.doc.pointer(&format!("{at}/y")), Some(&json!("quarter_turn")));
    assert_eq!(p.doc.pointer(&format!("{at}/counted_from")), Some(&json!("birth")));
    let mut alone = wave.clone();
    alone["random"] = json!("separate");
    let refused =
        json!({"particles": {"force": {"system": system, "index": index, "force": {"oscillate": alone}}}});
    assert!(run(&mut p, refused).is_err(), "the own number needs the shared draw");
    let fields = reiwand_editor::inspect::fields(&p.doc, &at);
    let widget =
        |key: &str| fields.iter().find(|f| f.pointer == format!("{at}/{key}")).map(|f| f.widget.clone());
    assert_eq!(widget("number").as_deref(), Some("enum"));
    assert_eq!(widget("y").as_deref(), Some("variant"));
    assert_eq!(widget("counted_from").as_deref(), Some("enum"));
}
