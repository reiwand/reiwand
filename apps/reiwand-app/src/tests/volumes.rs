#[test]
fn the_tray_volume_follows_the_rules_of_the_app_slider() {
    let read =
        |path: &str| std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let light = read("qml/VolumeLight.qml");
    let (app, tray) =
        (read("qml/VolumeSlider.qml"), read("../../integrations/plasma-tray/contents/ui/Volume.qml"));
    assert!(app.contains("VolumeLight {") && app.contains("keys: level.visualFocus || button.visualFocus"));
    for (name, text) in [("app", &light), ("tray", &tray)] {
        assert!(text.contains("HoverHandler {") && text.contains("WheelHandler {"), "{name} pointer rule");
        assert!(text.contains("hover.hovered || "), "the {name} pill does not light under the pointer");
        assert!(text.contains("event.accepted = true"), "the {name} wheel also scrolls the page");
        assert!(text.contains("slider.increase()") || text.contains("level.increase()"), "{name} step");
    }
    for (name, text) in [("app", &app), ("tray", &tray)] {
        assert!(text.contains("wheelEnabled: false"), "the {name} slider moves twice per wheel turn");
    }
    assert!(
        tray.contains("level.visualFocus || speaker.visualFocus"),
        "the tray pill lights on a click only"
    );
    assert!(
        tray.matches("ringed: false").count() == 2,
        "the tray pill shows the focus rings of its pieces too"
    );
}
