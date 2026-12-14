use super::qml_files;

#[test]
fn package_details_wrap_the_inputs_and_the_preview_text_names_its_kind() {
    let files = qml_files();
    let text = |name: &str| files.iter().find(|(n, _)| n == name).map(|(_, t)| t.clone()).unwrap();
    let facts = text("ItemFacts.qml");
    assert!(facts.contains("\"label\": App.tr(\"Uses\")"));
    assert!(
        facts.contains("value: lengthy ? \"\" : modelData.text")
            && facts.contains("note: lengthy ? modelData.text : \"\"")
    );
    let about = text("PackageAbout.qml");
    assert!(about.contains("App.markup(about.info.description)") && about.contains("wrapMode: Text.Wrap"));
    let preview = text("PackagePreview.qml");
    assert!(preview.contains("preview.web ? App.tr(\"Reload builds the page"));
    assert!(preview.contains("The preview appears here while reiwandd runs."));
}
