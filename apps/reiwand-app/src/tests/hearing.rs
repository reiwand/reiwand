use serde_json::json;

#[test]
fn the_editor_sounds_only_while_its_preview_plays() {
    let quiet = json!({});
    assert!(!crate::scenedoc::sounds(false, &quiet), "a paused preview sounds");
    assert!(crate::scenedoc::sounds(true, &quiet), "a playing preview is silent");
    let picked = json!({ (reiwand_editor::sounds::LISTEN): { "asset": "none" } });
    assert!(crate::scenedoc::sounds(false, &picked), "one sound listened to from the Sounds panel is silent");
    let dropped = json!({ (reiwand_editor::sounds::LISTEN): null });
    assert!(!crate::scenedoc::sounds(false, &dropped), "a sound no longer listened to keeps sounding");
    let shown = crate::scenedoc::heard(&json!({}), crate::scenedoc::sounds(true, &quiet));
    assert!(shown.contains("\"listen\":true"), "the playing preview does not ask the service to be heard");
}
