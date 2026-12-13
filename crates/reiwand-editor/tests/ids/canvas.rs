use super::{act, at, scene};
use serde_json::{Value, json};

#[test]
fn the_canvas_takes_a_screen_size_a_still_frame_from_the_playhead_and_a_fresh_seed() {
    let root = tempfile::tempdir().unwrap();
    let mut p = scene(&root, "clock");
    let phone = reiwand_editor::actions::SCREENS.iter().find(|(n, _)| n.starts_with("Phone")).unwrap().1;
    act(&mut p, json!({"canvas": {"size": {"size": phone}}})).unwrap();
    assert_eq!(at(&p, "/scene/canvas/size"), json!(phone));
    assert!(act(&mut p, json!({"canvas": {"size": {"size": [0, 100]}}})).is_err());
    act(&mut p, json!({"canvas": {"clock": {"poster": 2.3456}}})).unwrap();
    assert_eq!(at(&p, "/scene/clock/poster_time"), json!(2.346));
    act(&mut p, json!({"canvas": {"clock": {"fresh": true}}})).unwrap();
    assert_eq!(at(&p, "/scene/clock/seed"), Value::Null);
    assert!(p.doc.pointer("/scene/clock/seed").is_some());
    act(&mut p, json!({"canvas": {"clock": {"seed": 7}}})).unwrap();
    assert_eq!(at(&p, "/scene/clock/seed"), json!(7));
    assert!(act(&mut p, json!({"canvas": {"clock": {"poster": -1}}})).is_err());
    assert!(reiwand_editor::check::check(&p.doc).is_empty());
}

#[test]
fn the_canvas_sets_the_pace_of_the_clock_and_how_fast_the_scene_hears() {
    let root = tempfile::tempdir().unwrap();
    let mut p = scene(&root, "clock");
    act(&mut p, json!({"canvas": {"clock": {"step": 10, "max_fps": 30}}})).unwrap();
    assert_eq!((at(&p, "/scene/clock/step"), at(&p, "/scene/clock/max_fps")), (json!(10.0), json!(30)));
    for display in [json!("display"), json!(0)] {
        act(&mut p, json!({"canvas": {"clock": {"max_fps": 24}}})).unwrap();
        act(&mut p, json!({"canvas": {"clock": {"max_fps": display}}})).unwrap();
        assert_eq!(at(&p, "/scene/clock/max_fps"), json!("display"));
    }
    for bad in
        [json!({"step": 0.5}), json!({"step": 4000}), json!({"max_fps": 241}), json!({"max_fps": "fast"})]
    {
        assert!(act(&mut p, json!({"canvas": {"clock": bad}})).is_err(), "{bad}");
    }
    assert!(p.doc.pointer("/scene/audio").is_none_or(Value::is_null));
    act(&mut p, json!({"canvas": {"audio": {"attack": 0.05}}})).unwrap();
    let block = at(&p, "/scene/audio");
    let usual = serde_json::to_value(reiwand_scene::Hearing::default()).unwrap();
    assert_eq!(block["attack"], json!(0.05));
    assert_eq!(
        block.as_object().unwrap().len(),
        usual.as_object().unwrap().len(),
        "the block carries every field"
    );
    act(&mut p, json!({"canvas": {"audio": {"release": 1.5}}})).unwrap();
    assert_eq!((at(&p, "/scene/audio/attack"), at(&p, "/scene/audio/release")), (json!(0.05), json!(1.5)));
    assert!(act(&mut p, json!({"canvas": {"audio": {"attack": 3}}})).is_err());
    assert!(act(&mut p, json!({"canvas": {"audio": {"release": 0.001}}})).is_err());
    assert!(reiwand_editor::check::check(&p.doc).is_empty());
    act(&mut p, json!({"canvas": {"audio": {"off": true}}})).unwrap();
    assert!(p.doc.pointer("/scene/audio").is_none_or(Value::is_null));
}
