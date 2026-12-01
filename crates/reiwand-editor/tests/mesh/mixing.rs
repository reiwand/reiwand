use super::kit::{act, rigged};
use reiwand_editor::inspect::fields_from;
use serde_json::json;

#[test]
fn a_mesh_layer_offers_how_its_edges_mix_and_writes_the_choice() {
    let root = tempfile::tempdir().unwrap();
    let mut p = rigged(&root);
    let at = reiwand_editor::layers::find(&p.doc, "net").unwrap();
    assert_eq!(p.doc.pointer(&format!("{at}/alpha_mix")).unwrap(), "light");
    let fields = fields_from(None, &p.doc, &at, 0.0, &Default::default());
    let field = fields.iter().find(|f| f.key == "alpha_mix").expect("alpha_mix is not offered");
    assert_eq!((field.widget.as_str(), json!(field.options)), ("enum", json!(["light", "canvas"])));
    act(&mut p, json!({ "set": { "pointer": format!("{at}/alpha_mix"), "value": "canvas" } })).unwrap();
    assert_eq!(p.doc.pointer(&format!("{at}/alpha_mix")).unwrap(), "canvas");
    let found = reiwand_editor::check::review(&p.doc, Some(&p.dir));
    assert!(found.iter().all(|f| f.warning), "{found:?}");
}
