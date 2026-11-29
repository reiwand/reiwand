use super::qml_files;

/// The buttons of a QML file that show an icon and carry no name: no `text`, `Accessible.name` or
/// `action` among their own properties. A screen reader would read them as "button".
fn unnamed(text: &str) -> Vec<usize> {
    let lines: Vec<&str> = text.lines().collect();
    let depth = |line: &str| line.len() - line.trim_start().len();
    let opens = |line: &str| {
        let t = line.trim_start();
        ["QQC2.ToolButton {", "QQC2.Button {", "QQC2.RoundButton {", "ToolButton {", "Button {"].contains(&t)
    };
    let mut found = Vec::new();
    for (at, line) in lines.iter().enumerate().filter(|(_, line)| opens(line)) {
        let inner = depth(line) + 4;
        let own: Vec<&str> = (lines[at + 1..].iter())
            .take_while(|l| !(l.trim() == "}" && depth(l) == depth(line)))
            .filter(|l| depth(l) == inner)
            .map(|l| l.trim())
            .collect();
        let icon = own.iter().any(|p| p.starts_with("icon.name:") || p.starts_with("icon.source:"));
        let named = own
            .iter()
            .any(|p| p.starts_with("text:") || p.starts_with("Accessible.name:") || p.starts_with("action:"));
        if icon && !named {
            found.push(at + 1);
        }
    }
    found
}

#[test]
fn every_button_that_shows_an_icon_has_a_name() {
    let missing: Vec<String> = qml_files()
        .iter()
        .flat_map(|(name, text)| unnamed(text).into_iter().map(move |line| format!("{name}:{line}")))
        .collect();
    assert!(missing.is_empty(), "buttons with an icon and no name a screen reader can read: {missing:?}");
}

#[test]
fn a_button_with_only_an_icon_is_found() {
    let qml = "Item {\n    QQC2.ToolButton {\n        icon.name: \"go-up\"\n        onClicked: x()\n    }\n\n    QQC2.ToolButton {\n        icon.name: \"edit-delete\"\n        text: App.tr(\"Remove\")\n    }\n}\n";
    assert_eq!(unnamed(qml), [2]);
}
