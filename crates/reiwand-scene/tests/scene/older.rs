use super::*;

#[test]
fn a_scene_of_an_older_schema_is_refused_with_the_reason_and_the_way_out() {
    let text = SAMPLE.replacen("reiwand.scene/3", "reiwand.scene/2", 1);
    let Err(error) = Scene::from_json(&text) else { panic!("an older scene was read") };
    let said = error.to_string();
    assert!(
        said.contains("reiwand.scene/2")
            && said.contains("no longer read")
            && said.contains("reiwand.scene/3"),
        "{said}"
    );
    let other = SAMPLE.replacen("reiwand.scene/3", "other/9", 1);
    assert!(Scene::from_json(&other).unwrap_err().to_string().contains("unsupported schema"));
}
