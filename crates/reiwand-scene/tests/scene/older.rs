use super::*;

#[test]
fn a_scene_of_an_older_schema_is_refused_in_plain_words_with_the_way_out() {
    let text = SAMPLE.replacen("reiwand.scene/9", "reiwand.scene/8", 1);
    let Err(error) = Scene::from_json(&text) else { panic!("an older scene was read") };
    let said = error.to_string();
    let plain = "This version of Reiwand cannot read this scene: it was made for an older version (reiwand.scene/8). \
        To use it again, write in its file the fields that reiwand.scene/9 adds and build the package again";
    assert_eq!(said, format!("invalid scene: {plain}"));
    let read: Scene = serde_json::from_str(&text).unwrap();
    assert_eq!(read.validate(&props()), [Issue::Older("reiwand.scene/8".into())]);
    let other = SAMPLE.replacen("reiwand.scene/9", "other/9", 1);
    assert!(Scene::from_json(&other).unwrap_err().to_string().contains("unsupported schema"));
}
