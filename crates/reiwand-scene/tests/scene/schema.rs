use super::*;

#[test]
fn a_scene_of_another_schema_is_refused_with_the_one_that_is_read() {
    let text = SAMPLE.replacen("reiwand.scene/1", "reiwand.scene/2", 1);
    let Err(error) = Scene::from_json(&text) else { panic!("a scene of another schema was read") };
    let plain = "unsupported schema \"reiwand.scene/2\", expected \"reiwand.scene/1\"";
    assert_eq!(error.to_string(), format!("invalid scene: {plain}"));
    let read: Scene = serde_json::from_str(&text).unwrap();
    assert_eq!(read.validate(&props()), [Issue::Schema("reiwand.scene/2".into())]);
    let other = SAMPLE.replacen("reiwand.scene/1", "other/9", 1);
    assert!(Scene::from_json(&other).unwrap_err().to_string().contains("unsupported schema"));
}
