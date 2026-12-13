use super::*;
use crate::inputs::needs::record;
use std::collections::BTreeMap;

#[test]
fn a_scene_leaves_only_when_no_screen_shows_it_any_more() {
    let mut shown = BTreeMap::new();
    let lake = "org.example.lake";
    assert_eq!(record(&mut shown, "DP-1", Some(scene(SEA, "sha256:aa", true, false))), (true, None));
    assert_eq!(record(&mut shown, "DP-1", Some(scene(SEA, "sha256:aa", true, false))), (false, None));
    assert_eq!(record(&mut shown, "DP-2", Some(scene(SEA, "sha256:aa", true, false))), (true, None));
    let changed = record(&mut shown, "DP-1", Some(scene(lake, "sha256:bb", false, true)));
    assert_eq!(changed, (true, None), "the scene still on another screen was taken as gone");
    assert_eq!(
        record(&mut shown, "DP-2", None),
        (true, Some(SEA.into())),
        "the last screen of a scene changed"
    );
    assert_eq!(
        record(&mut shown, "DP-1", None),
        (true, Some(lake.into())),
        "a removed screen took its scene"
    );
    assert_eq!(record(&mut shown, "DP-1", None), (false, None));
}
