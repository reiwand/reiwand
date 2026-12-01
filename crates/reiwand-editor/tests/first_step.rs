use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use serde_json::{Value, json};

fn run(p: &mut Project, action: Value) -> anyhow::Result<()> {
    p.act(&serde_json::from_value::<Action>(action)?).map(drop)
}

#[test]
fn a_system_takes_its_first_step_on_the_first_frame_until_an_action_moves_it_one_step_in() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    unsafe { std::env::set_var("XDG_CACHE_HOME", state.path().join("cache")) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("particles", "org.example.first", "First", "en").unwrap();
    let mut p = Project::create(&root.path().join("first"), doc).unwrap();
    let system = p.doc["scene"]["particles"].as_object().unwrap().keys().next().unwrap().clone();
    let word = |p: &Project| p.doc["scene"]["particles"][&system]["first_step"].clone();
    assert_eq!(word(&p), json!("at_start"));
    run(&mut p, json!({"particles": {"create": {"system": "more"}}})).unwrap();
    assert_eq!(p.doc["scene"]["particles"]["more"]["first_step"], json!("at_start"));
    run(&mut p, json!({"particles": {"settings": {"system": system, "first_step": "one_step_in"}}})).unwrap();
    assert_eq!(word(&p), json!("one_step_in"));
    let wrong = json!({"particles": {"settings": {"system": system, "first_step": "later"}}});
    assert!(run(&mut p, wrong).is_err());
    assert_eq!(word(&p), json!("one_step_in"), "a refused word changes nothing");
    run(&mut p, json!({"particles": {"settings": {"system": system, "prewarm": 1}}})).unwrap();
    assert_eq!(word(&p), json!("one_step_in"), "other settings leave it");
}

#[test]
fn a_system_slows_with_the_exponential_drag_until_an_action_makes_it_linear() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    unsafe { std::env::set_var("XDG_CACHE_HOME", state.path().join("cache")) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("particles", "org.example.law", "Law", "en").unwrap();
    let mut p = Project::create(&root.path().join("law"), doc).unwrap();
    let system = p.doc["scene"]["particles"].as_object().unwrap().keys().next().unwrap().clone();
    let word = |p: &Project| p.doc["scene"]["particles"][&system]["drag_law"].clone();
    assert_eq!(word(&p), json!("exponential"));
    run(&mut p, json!({"particles": {"create": {"system": "more"}}})).unwrap();
    assert_eq!(p.doc["scene"]["particles"]["more"]["drag_law"], json!("exponential"));
    run(&mut p, json!({"particles": {"settings": {"system": system, "drag_law": "linear"}}})).unwrap();
    assert_eq!(word(&p), json!("linear"));
    assert!(
        run(&mut p, json!({"particles": {"settings": {"system": system, "drag_law": "quadratic"}}})).is_err()
    );
    assert_eq!(word(&p), json!("linear"), "a refused word changes nothing");
}
