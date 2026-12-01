use reiwand_editor::check::check;
use reiwand_editor::starters::starter;

#[test]
fn invert_on_a_text_binding_is_a_warning_on_its_field() {
    let mut doc = starter("clock", "org.example.test", "Test", "en").unwrap();
    doc["scene"]["layers"][1]["text"]["invert"] = true.into();
    let found: Vec<(String, bool, String)> = check(&doc)
        .into_iter()
        .filter(|p| p.message.contains("invert"))
        .map(|p| (p.pointer, p.warning, p.message))
        .collect();
    let said = "/layers/1/text/invert: Turn around does nothing on a text, so it is left out".to_string();
    assert_eq!(found, [("/scene/layers/1/text/invert".to_string(), true, said)]);
}
