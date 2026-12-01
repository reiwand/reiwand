use super::kit::{act, rigged};
use reiwand_editor::inspect::fields_from;
use serde_json::json;

#[test]
fn a_mesh_layer_offers_how_its_edges_mix_and_how_its_texture_is_smoothed_and_writes_the_choice() {
    let root = tempfile::tempdir().unwrap();
    let mut p = rigged(&root);
    let at = reiwand_editor::layers::find(&p.doc, "net").unwrap();
    let made = &p.doc.pointer(&at).unwrap().clone();
    assert_eq!((&made["alpha_mix"], &made["filter_values"]), (&json!("light"), &json!("light")));
    let fields = fields_from(None, &p.doc, &at, 0.0, &Default::default());
    for (key, options) in
        [("alpha_mix", json!(["light", "canvas"])), ("filter_values", json!(["light", "stored"]))]
    {
        let field = fields.iter().find(|f| f.key == key).unwrap_or_else(|| panic!("{key} is not offered"));
        assert_eq!((field.widget.as_str(), json!(field.options)), ("enum", options), "{key}");
    }
    for (key, value) in [("alpha_mix", "canvas"), ("filter_values", "stored")] {
        act(&mut p, json!({ "set": { "pointer": format!("{at}/{key}"), "value": value } })).unwrap();
        assert_eq!(p.doc.pointer(&format!("{at}/{key}")).unwrap(), value);
    }
    let found = reiwand_editor::check::review(&p.doc, Some(&p.dir));
    assert!(found.iter().all(|f| f.warning), "{found:?}");
}

#[test]
fn an_image_layer_offers_how_its_picture_is_smoothed_and_writes_the_choice() {
    let root = tempfile::tempdir().unwrap();
    let mut p = rigged(&root);
    act(&mut p, json!({ "add_layer": { "kind": "image", "id": "sky", "source": "fox" } })).unwrap();
    let at = reiwand_editor::layers::find(&p.doc, "sky").unwrap();
    assert_eq!(p.doc.pointer(&format!("{at}/filter_values")).unwrap(), "light");
    let fields = fields_from(None, &p.doc, &at, 0.0, &Default::default());
    let field = fields.iter().find(|f| f.key == "filter_values").expect("filter_values is not offered");
    assert_eq!((field.widget.as_str(), json!(field.options)), ("enum", json!(["light", "stored"])));
    act(&mut p, json!({ "set": { "pointer": format!("{at}/filter_values"), "value": "stored" } })).unwrap();
    assert_eq!(p.doc.pointer(&format!("{at}/filter_values")).unwrap(), "stored");
}
