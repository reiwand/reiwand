use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use serde_json::{Value, json};

fn run(p: &mut Project, action: Value) -> anyhow::Result<()> {
    p.act(&serde_json::from_value::<Action>(action)?).map(drop)
}

#[test]
fn a_text_hands_its_effects_premultiplied_colour_until_an_action_blends_it_over_what_is_behind() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    unsafe { std::env::set_var("XDG_CACHE_HOME", state.path().join("cache")) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("empty", "org.example.input", "Input", "en").unwrap();
    let mut p = Project::create(&root.path().join("input"), doc).unwrap();
    run(&mut p, json!({"add_layer": {"kind": "text", "id": "title"}})).unwrap();
    run(&mut p, json!({"add_layer": {"kind": "solid", "id": "smoke"}})).unwrap();
    let field = |p: &Project, id: &str| {
        let layers = p.doc["scene"]["layers"].as_array().unwrap();
        layers.iter().find(|l| l["id"] == id).and_then(|l| l.get("effect_input").cloned())
    };
    assert_eq!(field(&p, "title"), None);
    run(&mut p, json!({"effects": {"add": {"layer": "title", "effect": "vignette"}}})).unwrap();
    run(&mut p, json!({"effects": {"add": {"layer": "smoke", "effect": "vignette"}}})).unwrap();
    assert_eq!((field(&p, "title"), field(&p, "smoke")), (Some(json!("premultiplied")), None));
    run(&mut p, json!({"layer": {"effect_input": {"layer": "title", "input": "blended"}}})).unwrap();
    run(&mut p, json!({"effects": {"add": {"layer": "title", "effect": "film_grain"}}})).unwrap();
    assert_eq!(field(&p, "title"), Some(json!("blended")), "a second effect keeps the word");
    assert!(
        run(&mut p, json!({"layer": {"effect_input": {"layer": "title", "input": "straight"}}})).is_err()
    );
    assert!(run(&mut p, json!({"layer": {"effect_input": {"layer": "smoke", "input": "blended"}}})).is_err());
    assert_eq!(field(&p, "title"), Some(json!("blended")), "a refused word changes nothing");
    run(&mut p, json!({"add_layer": {"kind": "text", "id": "set"}})).unwrap();
    let at = p.doc["scene"]["layers"].as_array().unwrap().iter().position(|l| l["id"] == "set").unwrap();
    let vignette = json!([{ "effect": "vignette", "params": {} }]);
    run(&mut p, json!({"set": {"pointer": format!("/scene/layers/{at}/effects"), "value": vignette}}))
        .unwrap();
    assert_eq!(field(&p, "set"), Some(json!("premultiplied")), "an effects list set at once");
}
