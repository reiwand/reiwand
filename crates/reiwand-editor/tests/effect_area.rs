use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use serde_json::{Value, json};

fn run(p: &mut Project, action: Value) -> anyhow::Result<()> {
    p.act(&serde_json::from_value::<Action>(action)?).map(drop)
}

#[test]
fn a_layer_lets_its_effects_see_it_only_inside_the_canvas_until_an_action_shows_them_all_of_it() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    unsafe { std::env::set_var("XDG_CACHE_HOME", state.path().join("cache")) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("empty", "org.example.area", "Area", "en").unwrap();
    let mut p = Project::create(&root.path().join("area"), doc).unwrap();
    run(&mut p, json!({"add_layer": {"kind": "solid", "id": "smoke"}})).unwrap();
    let field = |p: &Project| p.doc["scene"]["layers"][0].get("effect_area").cloned();
    assert_eq!(field(&p), None);
    run(&mut p, json!({"effects": {"add": {"layer": "smoke", "effect": "vignette"}}})).unwrap();
    assert_eq!(field(&p), Some(json!("canvas")));
    run(&mut p, json!({"layer": {"effect_area": {"layer": "smoke", "area": "layer"}}})).unwrap();
    run(&mut p, json!({"effects": {"add": {"layer": "smoke", "effect": "film_grain"}}})).unwrap();
    assert_eq!(field(&p), Some(json!("layer")), "a second effect keeps the word");
    assert!(run(&mut p, json!({"layer": {"effect_area": {"layer": "smoke", "area": "screen"}}})).is_err());
    assert!(run(&mut p, json!({"layer": {"effect_area": {"layer": "nope", "area": "canvas"}}})).is_err());
    assert_eq!(field(&p), Some(json!("layer")), "a refused word changes nothing");
}
