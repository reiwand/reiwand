use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use serde_json::{Value, json};

fn run(p: &mut Project, action: Value) -> anyhow::Result<()> {
    p.act(&serde_json::from_value::<Action>(action)?).map(drop)
}

#[test]
fn a_layer_runs_its_effects_on_the_screen_until_an_action_chooses_its_picture() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    unsafe { std::env::set_var("XDG_CACHE_HOME", state.path().join("cache")) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("empty", "org.example.dense", "Dense", "en").unwrap();
    let mut p = Project::create(&root.path().join("dense"), doc).unwrap();
    run(&mut p, json!({"add_layer": {"kind": "solid", "id": "smoke"}})).unwrap();
    assert_eq!(p.doc["scene"]["layers"][0].get("effect_density"), None);
    run(&mut p, json!({"effects": {"add": {"layer": "smoke", "effect": "vignette"}}})).unwrap();
    assert_eq!(p.doc["scene"]["layers"][0]["effect_density"], json!("screen"));
    for density in ["picture", "screen"] {
        run(&mut p, json!({"layer": {"effect_density": {"layer": "smoke", "density": density}}})).unwrap();
        assert_eq!(p.doc["scene"]["layers"][0]["effect_density"], json!(density));
    }
    run(&mut p, json!({"layer": {"effect_density": {"layer": "smoke", "density": "picture"}}})).unwrap();
    run(&mut p, json!({"effects": {"add": {"layer": "smoke", "effect": "film_grain"}}})).unwrap();
    assert_eq!(
        p.doc["scene"]["layers"][0]["effect_density"],
        json!("picture"),
        "a second effect keeps the word"
    );
    assert!(
        run(&mut p, json!({"layer": {"effect_density": {"layer": "smoke", "density": "texels"}}})).is_err()
    );
    assert!(
        run(&mut p, json!({"layer": {"effect_density": {"layer": "nope", "density": "screen"}}})).is_err()
    );
}
