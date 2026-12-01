#[test]
fn the_tray_volume_follows_the_rules_of_the_app_slider() {
    let read =
        |path: &str| std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let light = read("qml/VolumeLight.qml");
    let (app, tray) =
        (read("qml/VolumeSlider.qml"), read("../../integrations/plasma-tray/contents/ui/Volume.qml"));
    assert!(app.contains("VolumeLight {") && !app.contains("keys:"), "the keyboard lights the pill again");
    assert!(
        !app.contains("background: Rectangle") && !app.contains("property: \"lit\""),
        "a piece of the app volume hides the focus ring of the style"
    );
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

#[test]
fn every_volume_slider_owns_its_value_without_timers() {
    let read =
        |path: &str| std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    for path in [
        "qml/NowVolume.qml",
        "qml/OutputLoudness.qml",
        "qml/PackagePlayback.qml",
        "qml/SoundPicker.qml",
        "qml/SceneOption.qml",
        "../../integrations/plasma-tray/contents/ui/Head.qml",
    ] {
        let text = read(path);
        assert!(text.contains("ValueOwner {") && text.contains(".set("), "{path} does not own its value");
        assert!(!text.contains("Timer {"), "{path} still waits on a timer for the service");
    }
    let assets = read("../../scripts/plasma-assets.sh");
    assert!(assets.contains("qml/ValueOwner.qml"), "the tray does not carry the value owner");
}
