#[path = "support/whole.rs"]
mod whole;
use reiwand_editor::Project;
use reiwand_editor::actions::Action;
use serde_json::{Value, json};

fn act(p: &mut Project, action: Value) -> anyhow::Result<()> {
    p.act(&serde_json::from_value::<Action>(whole::action(p, action)).unwrap()).map(drop)
}

#[test]
fn every_way_of_giving_a_layer_its_first_effect_writes_how_it_drew_before() {
    let state = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("XDG_STATE_HOME", state.path()) };
    let root = tempfile::tempdir().unwrap();
    let doc = reiwand_editor::starters::starter("empty", "org.example.words", "Words", "en").unwrap();
    let mut p = Project::create(&root.path().join("words"), doc).unwrap();
    let vignette = json!({ "effect": "vignette", "params": {} });
    let layer = json!({ "blend_space": "canvas", "id": "whole", "type": "solid", "color": "#ffffff", "effects": [vignette] });
    act(&mut p, json!({ "set": { "pointer": "/scene/layers", "value": [layer] } })).unwrap();
    act(&mut p, json!({"add_layer": {"kind": "solid", "id": "set"}})).unwrap();
    act(&mut p, json!({"add_layer": {"kind": "solid", "id": "added"}})).unwrap();
    let at = |p: &Project, id: &str| {
        let list = p.doc["scene"]["layers"].as_array().unwrap();
        list.iter().position(|l| l["id"] == id).unwrap()
    };
    let set = format!("/scene/layers/{}/effects", at(&p, "set"));
    act(&mut p, json!({ "set": { "pointer": set, "value": [vignette] } })).unwrap();
    let added = format!("/scene/layers/{}/effects/-", at(&p, "added"));
    act(&mut p, json!({ "add": { "pointer": added, "value": vignette } })).unwrap();
    for id in ["whole", "set", "added"] {
        let l = &p.doc["scene"]["layers"][at(&p, id)];
        let words = ["effect_density", "effect_edge", "effect_output", "effect_plane", "effect_area"]
            .map(|k| l[k].clone());
        let old = [json!("screen"), json!("exact"), json!("premultiplied"), json!("screen"), json!("canvas")];
        assert_eq!(words, old, "{id}");
    }
    let left = reiwand_editor::package::problems(&p.dir, &p.doc);
    let words: Vec<_> = left
        .iter()
        .filter(|p| p.pointer.rsplit('/').next().is_some_and(|k| k.starts_with("effect_")))
        .collect();
    assert!(words.is_empty(), "{words:?}");
}
