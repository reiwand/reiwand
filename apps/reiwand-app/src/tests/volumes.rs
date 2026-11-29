/// The tray's own volume control follows the same rules as the app's shared slider, which a check of
/// the app exercises: lit with any focus, and the wheel taken on a scrolling panel only with the focus.
#[test]
fn the_tray_volume_follows_the_rules_of_the_app_slider() {
    let read =
        |path: &str| std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let (app, tray) =
        (read("qml/VolumeSlider.qml"), read("../../integrations/plasma-tray/contents/ui/Volume.qml"));
    for (name, text) in [("app", &app), ("tray", &tray)] {
        assert!(
            text.contains("wheelEnabled: activeFocus || !volume.scrolled"),
            "the {name} wheel rule changed"
        );
        assert!(text.contains("scroller.interactive && (scroller.contentHeight > scroller.height"), "{name}");
        assert!(text.contains(".activeFocus || "), "the {name} pill does not light on every focus");
    }
    assert!(
        tray.matches("ringed: false").count() == 2,
        "the tray pill shows the focus rings of its pieces too"
    );
}
