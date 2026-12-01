use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use serde_json::{Value, json};

fn run(p: &mut Project, action: Value) -> anyhow::Result<()> {
    p.act(&serde_json::from_value::<Action>(action)?).map(drop)
}

#[test]
fn a_layer_draws_its_effects_as_before_until_an_action_changes_its_last_draw() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    unsafe { std::env::set_var("XDG_CACHE_HOME", state.path().join("cache")) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("empty", "org.example.last", "Last", "en").unwrap();
    let mut p = Project::create(&root.path().join("last"), doc).unwrap();
    run(&mut p, json!({"add_layer": {"kind": "solid", "id": "smoke"}})).unwrap();
    let field = |p: &Project, key: &str| p.doc["scene"]["layers"][0].get(key).cloned();
    assert_eq!((field(&p, "effect_edge"), field(&p, "effect_output")), (None, None));
    run(&mut p, json!({"effects": {"add": {"layer": "smoke", "effect": "vignette"}}})).unwrap();
    assert_eq!(field(&p, "effect_edge"), Some(json!("exact")));
    assert_eq!(field(&p, "effect_output"), Some(json!("premultiplied")));
    run(&mut p, json!({"layer": {"effect_edge": {"layer": "smoke", "edge": "inset"}}})).unwrap();
    run(&mut p, json!({"layer": {"effect_output": {"layer": "smoke", "output": "straight"}}})).unwrap();
    run(&mut p, json!({"effects": {"add": {"layer": "smoke", "effect": "film_grain"}}})).unwrap();
    assert_eq!(field(&p, "effect_edge"), Some(json!("inset")), "a second effect keeps the word");
    assert_eq!(field(&p, "effect_output"), Some(json!("straight")), "a second effect keeps the word");
    assert!(run(&mut p, json!({"layer": {"effect_edge": {"layer": "smoke", "edge": "inside"}}})).is_err());
    assert!(run(&mut p, json!({"layer": {"effect_output": {"layer": "smoke", "output": "mixed"}}})).is_err());
    assert!(run(&mut p, json!({"layer": {"effect_edge": {"layer": "nope", "edge": "exact"}}})).is_err());
    assert_eq!(field(&p, "effect_edge"), Some(json!("inset")), "a refused word changes nothing");
}
