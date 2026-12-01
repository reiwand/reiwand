use super::{edit, project, system};
use serde_json::json;

#[test]
fn a_system_blend_is_a_word_that_is_always_written_and_only_the_known_ones_are_taken() {
    let root = tempfile::tempdir().unwrap();
    let mut p = project(&root);
    assert_eq!(system(&p)["render"]["blend"], "layer");
    edit(&mut p, "render", json!({"blend": "add"})).unwrap();
    assert_eq!(system(&p)["render"]["blend"], "add");
    assert!(edit(&mut p, "render", json!({"blend": "overlay"})).is_err());
    assert!(edit(&mut p, "render", json!({"blend": "none"})).is_err());
    assert_eq!(system(&p)["render"]["blend"], "add");
    edit(&mut p, "render", json!({"blend": "layer"})).unwrap();
    assert_eq!(system(&p)["render"]["blend"], "layer");
}
