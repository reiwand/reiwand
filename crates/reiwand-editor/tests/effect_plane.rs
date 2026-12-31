use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use serde_json::{Value, json};

fn run(p: &mut Project, action: Value) -> anyhow::Result<()> {
    p.act(&serde_json::from_value::<Action>(action)?).map(drop)
}

#[test]
fn a_layer_runs_its_effects_in_the_plane_of_the_screen_until_an_action_moves_them_to_its_own() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    unsafe { std::env::set_var("XDG_CACHE_HOME", state.path().join("cache")) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("empty", "org.example.plane", "Plane", "en").unwrap();
    let mut p = Project::create(&root.path().join("plane"), doc).unwrap();
    run(&mut p, json!({"add_layer": {"kind": "solid", "id": "smoke"}})).unwrap();
    let field = |p: &Project| p.doc["scene"]["layers"][0].get("effect_plane").cloned();
    assert_eq!(field(&p), None);
    run(&mut p, json!({"effects": {"add": {"layer": "smoke", "effect": "vignette"}}})).unwrap();
    assert_eq!(field(&p), Some(json!("screen")));
    run(&mut p, json!({"layer": {"effect_plane": {"layer": "smoke", "plane": "layer"}}})).unwrap();
    run(&mut p, json!({"effects": {"add": {"layer": "smoke", "effect": "film_grain"}}})).unwrap();
    assert_eq!(field(&p), Some(json!("layer")), "a second effect keeps the word");
    run(&mut p, json!({"layer": {"effect_plane": {"layer": "smoke", "plane": "layer_sharp"}}})).unwrap();
    assert_eq!(field(&p), Some(json!("layer_sharp")), "the sharp plane is a word of its own");
    run(&mut p, json!({"layer": {"effect_plane": {"layer": "smoke", "plane": "layer"}}})).unwrap();
    assert!(run(&mut p, json!({"layer": {"effect_plane": {"layer": "smoke", "plane": "picture"}}})).is_err());
    assert!(run(&mut p, json!({"layer": {"effect_plane": {"layer": "nope", "plane": "screen"}}})).is_err());
    assert_eq!(field(&p), Some(json!("layer")), "a refused word changes nothing");
}

#[test]
fn a_parameter_in_seconds_shows_its_unit_beside_its_value() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("empty", "org.example.blur", "Blur", "en").unwrap();
    let mut p = Project::create(&root.path().join("blur"), doc).unwrap();
    run(&mut p, json!({"add_layer": {"kind": "solid", "id": "smoke"}})).unwrap();
    run(&mut p, json!({"effects": {"add": {"layer": "smoke", "effect": "blur_motion"}}})).unwrap();
    let fields = reiwand_editor::inspect::fields(&p.doc, "/scene/layers/0/effects/0");
    let unit = |key: &str| fields.iter().find(|f| f.key == key).map(|f| f.unit.clone());
    assert_eq!((unit("shutter"), unit("length")), (Some("s".into()), Some(String::new())));
}
