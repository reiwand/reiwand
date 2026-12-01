use super::kit::{act, rigged};
use serde_json::json;

#[test]
fn a_mesh_layer_says_where_it_is_posed_and_can_be_changed_to_either_word() {
    let root = tempfile::tempdir().unwrap();
    let mut p = rigged(&root);
    let at = p.doc["scene"]["layers"].as_array().unwrap().iter().position(|l| l["id"] == "net").unwrap();
    let pointer = format!("/scene/layers/{at}/posing");
    assert_eq!(p.doc["scene"]["layers"][at]["posing"], json!("intermediate"));
    act(&mut p, json!({ "set": { "pointer": pointer, "value": "pixels" } })).unwrap();
    assert_eq!(p.doc["scene"]["layers"][at]["posing"], json!("pixels"));
    act(&mut p, json!({ "set": { "pointer": pointer, "value": "intermediate" } })).unwrap();
    assert_eq!(p.doc["scene"]["layers"][at]["posing"], json!("intermediate"));
}
