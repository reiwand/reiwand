use reiwand_scene::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn doc(more: Value) -> Value {
    let mut t = json!({ "blend_space": "canvas", "id": "t", "type": "text", "text": "Hi" });
    t.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [100, 50] }, "layers": [t] });
    serde_json::from_str(&reiwand_fill::whole(&text.to_string())).unwrap()
}

fn load(more: Value) -> Result<Scene, String> {
    Scene::load(&doc(more).to_string(), &BTreeMap::new()).map_err(|e| e.to_string())
}

#[test]
fn every_text_writes_its_hinting_and_none_asks_for_nothing() {
    let mut whole = doc(json!({}));
    assert_eq!(whole["layers"][0]["hinting"], "none");
    whole["layers"][0].as_object_mut().unwrap().remove("hinting");
    let refused = Scene::load(&whole.to_string(), &BTreeMap::new()).map(|_| ()).unwrap_err();
    assert!(refused.to_string().contains("hinting"), "{refused}");
    let plain = load(json!({ "hinting": "none", "outline": { "color": "#000000", "width": 2 } })).unwrap();
    assert!(!plain.features().contains("text_hinting"));
    assert!(load(json!({ "hinting": "light" })).is_err());
}

#[test]
fn auto_hinting_asks_for_its_feature_and_needs_the_letters_drawn_at_their_size() {
    let hinted = load(json!({ "hinting": "auto" })).unwrap();
    assert!(hinted.features().contains("text_hinting"));
    let outlined =
        json!({ "hinting": "auto", "render": "raster", "outline": { "color": "#000000", "width": 2 } });
    assert!(load(outlined).is_ok());
    for more in [
        json!({ "hinting": "auto", "render": "sdf" }),
        json!({ "hinting": "auto", "render": "auto", "shadow": { "color": "#000000", "offset": [2, 2], "blur": 2 } }),
        json!({ "hinting": "auto", "render": "auto", "blur": 1 }),
    ] {
        let refused = load(more.clone()).err().unwrap_or_else(|| panic!("{more} was taken"));
        assert!(refused.contains("/layers/0/hinting"), "{refused}");
    }
}

#[test]
fn every_text_writes_how_its_letters_are_drawn_and_own_boxes_ask_for_their_feature() {
    let mut whole = doc(json!({}));
    assert_eq!(whole["layers"][0]["letters"], "one_picture");
    assert!(!load(json!({})).unwrap().features().contains("text_letter_boxes"));
    whole["layers"][0].as_object_mut().unwrap().remove("letters");
    let refused = Scene::load(&whole.to_string(), &BTreeMap::new()).map(|_| ()).unwrap_err().to_string();
    assert!(refused.contains("letters"), "{refused}");
    let boxed = load(json!({ "letters": "own_boxes" })).unwrap();
    assert!(boxed.features().contains("text_letter_boxes"));
    let refused = load(json!({ "letters": "own_boxes", "render": "sdf" })).err().unwrap_or_default();
    assert!(refused.contains("/layers/0/letters"), "{refused}");
    assert!(load(json!({ "letters": "boxes" })).is_err());
}
