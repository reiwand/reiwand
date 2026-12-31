use super::*;

#[test]
fn a_scene_of_another_schema_is_refused_with_the_one_that_is_read() {
    let text = SAMPLE.replacen("reiwand.scene/2", "reiwand.scene/3", 1);
    let Err(error) = Scene::from_json(&text) else { panic!("a scene of another schema was read") };
    let plain = "unsupported schema \"reiwand.scene/3\", expected \"reiwand.scene/2\"";
    assert_eq!(error.to_string(), format!("invalid scene: {plain}"));
    let read: Scene = serde_json::from_str(&text).unwrap();
    assert_eq!(read.validate(&props()), [Issue::Schema("reiwand.scene/3".into())]);
    let other = SAMPLE.replacen("reiwand.scene/2", "other/9", 1);
    assert!(Scene::from_json(&other).unwrap_err().to_string().contains("unsupported schema"));
}

#[test]
fn a_scene_of_the_previous_format_is_converted_and_any_other_is_left() {
    let old = SAMPLE.replacen("reiwand.scene/2", "reiwand.scene/1", 1);
    assert!(Scene::from_json(&old).is_err());
    let fresh = reiwand_scene::upgrade::upgraded(&old).unwrap();
    let (mut before, after): (serde_json::Value, serde_json::Value) =
        (serde_json::from_str(&old).unwrap(), serde_json::from_str(&fresh).unwrap());
    before["schema"] = "reiwand.scene/2".into();
    assert_eq!(before, after, "a scene that already writes every word changes its format word only");
    let mut bare: serde_json::Value = serde_json::from_str(&old).unwrap();
    let render = |v: &mut serde_json::Value| v["particles"]["sparks"]["render"].take();
    let mut drawn = render(&mut bare);
    drawn["trail"].as_object_mut().unwrap().remove("look");
    drawn["rope"] = serde_json::json!({ "width": 4 });
    bare["particles"]["sparks"]["render"] = drawn;
    let mut turned: serde_json::Value =
        serde_json::from_str(&reiwand_scene::upgrade::upgraded(&bare.to_string()).unwrap()).unwrap();
    let drawn = render(&mut turned);
    assert_eq!((&drawn["trail"]["look"], &drawn["rope"]["uv_by"]), (&"kept".into(), &"order".into()));
    assert_eq!(drawn["rope"]["width"], 4);
    Scene::from_json(&reiwand_fill::whole(&fresh)).unwrap();
    assert_eq!(reiwand_scene::upgrade::upgraded(&fresh), None, "a second pass converts nothing");
    for other in ["reiwand.scene/0", "reiwand.scene/3", "other/1"] {
        let text = SAMPLE.replacen("reiwand.scene/2", other, 1);
        assert_eq!(reiwand_scene::upgrade::upgraded(&text), None, "{other}");
    }
    assert_eq!(reiwand_scene::upgrade::upgraded("{"), None);
    assert_eq!(reiwand_scene::upgrade::upgraded("{}"), None);
}
