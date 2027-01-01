use super::notes::{measured, note, off, page_notes, sandbox_lines, sandbox_note};
use super::{hdr, pending};
use crate::fixture;
use reiwand_core::model::OutputState;
use serde_json::json;

fn shown(reason: &str, cost: f64, auto: &str) -> OutputState {
    fixture::output(json!({ "width": 64, "height": 32, "kind": "scene", "quality": "q0",
        "quality_reason": reason, "quality_cost": cost,
        "quality_budget": if cost > 0.0 { 4.0 } else { 0.0 }, "quality_auto": auto }))
}

#[test]
fn a_chosen_level_on_a_scene_heavy_only_in_model_triangles_still_warns() {
    for reason in ["user", "device", "slow"] {
        let triangles = note(&shown(reason, 0.0, "heavy")).unwrap();
        assert!(triangles.starts_with("this scene draws more model triangles than this device holds"));
        assert!(triangles.ends_with("at every level"), "{triangles}");
    }
    let over = note(&shown("user", 6.0, "heavy")).unwrap();
    assert!(over.starts_with("this scene costs 6.0 units a frame at q0, more than the 4"), "{over}");
    assert!(over.ends_with("battery use rise at every level"), "{over}");
    assert_eq!(note(&shown("user", 0.0, "")), None);
}

#[test]
fn a_level_measured_too_slow_tells_its_frame_time_and_rate_instead_of_the_estimate() {
    let mut o = shown("user", 6.0, "lower");
    o.quality_timing = serde_json::from_value(json!({ "quality_frame_ms": 25.0, "quality_period_ms": 16.7,
        "quality_verdict": "lower" }))
    .unwrap();
    let slow = note(&o).unwrap();
    assert!(
        slow.starts_with("its frames take 25.0 ms on the graphics card at q0, more than the 16.7 ms"),
        "{slow}"
    );
    assert!(slow.contains("at 60 frames a second") && slow.ends_with("would lower it"), "{slow}");
    assert_eq!(measured(&o), "25.0 of 16.7 ms, lower");
    o.quality_timing.quality_frame_ms = None;
    assert!(
        note(&o).unwrap().starts_with("this scene costs 6.0 units"),
        "no measure falls back to the estimate"
    );
    assert_eq!(measured(&o), "not yet, lower");
    assert_eq!(note(&shown("user", 6.0, "")), None, "an estimate that measured frames disprove still warned");
    assert_eq!(measured(&shown("user", 0.0, "")), "");
}

#[test]
fn an_input_a_scene_uses_but_is_not_granted_shows_as_off() {
    let used = fixture::inputs(json!({ "scene": "org.example.sea", "audio": true,
        "pointer": true, "network": true, "granted": ["pointer"] }));
    assert_eq!(off(&used), ["audio", "network", "audio_network"]);
    let none = fixture::inputs(json!({ "scene": "org.example.sea", "audio": false,
        "pointer": true, "granted": ["pointer"] }));
    assert!(off(&none).is_empty());
}

#[test]
fn a_web_page_whose_sandbox_could_not_fully_start_warns_about_it() {
    assert_eq!(sandbox_note(&shown("user", 0.0, "")), None);
    let mut reduced = shown("user", 0.0, "");
    reduced.sandbox = "reduced".into();
    assert_eq!(
        sandbox_note(&reduced),
        Some("its web engine runs without part of its sandbox on this computer".to_owned())
    );
}

#[test]
fn the_reduced_sandbox_line_names_only_the_screens_asked_about() {
    let mut reduced = shown("user", 0.0, "");
    reduced.sandbox = "reduced".into();
    let mut state = std::collections::BTreeMap::new();
    state.insert("DP-1".into(), reduced);
    state.insert("DP-2".into(), shown("user", 0.0, ""));
    assert_eq!(sandbox_lines(&state, |_| true).len(), 1);
    assert!(sandbox_lines(&state, |n| n == "DP-2").is_empty());
    assert!(sandbox_lines(&state, |n| n == "DP-1")[0].starts_with("DP-1: its web engine"));
}

#[test]
fn the_hdr_line_says_how_the_colors_reach_the_desktop() {
    let mut o = shown("user", 0.0, "");
    o.hdr = serde_json::from_value(fixture::hdr(json!({ "choice": "on", "active": true, "offered": true,
        "display": true, "peak_nits": 800.0, "reference_nits": 203.0, "reason": "on", "encoding": "pq-own",
        "max_cll": 800, "max_fall": 203 })))
    .unwrap();
    assert_eq!(hdr(&o), "on on (on, 800 nits, PQ with its own description, MaxCLL 800)");
    o.hdr.encoding = "scrgb".into();
    assert_eq!(hdr(&o), "on on (on, 800 nits, scRGB)");
    o.hdr.active = false;
    assert_eq!(hdr(&o), "on off (on, 800 nits)");
}

#[test]
fn a_page_that_threw_and_a_picture_held_by_software_say_so_in_the_state_notes() {
    let mut o = shown("user", 0.0, "");
    assert!(page_notes(&o).is_empty());
    o.page_errors = vec!["RangeError: Incorrect locale information provided".into()];
    o.still = Some(reiwand_core::travel::Still::Software);
    let said = page_notes(&o);
    assert!(said[0].starts_with("the page reported an error and may not be drawing: RangeError"), "{said:?}");
    assert!(said[1].contains("playback.software_parallax true"), "{said:?}");
}

#[test]
fn only_effects_left_out_are_counted_as_staying_out_at_every_level() {
    let mut o = shown("user", 6.0, "heavy");
    o.left_out = vec![
        "the effect haze was left out: it is too slow for this graphics card".into(),
        "the layer sky was left out: its pictures do not fit in the picture memory of this device together with the others shown".into(),
        "the effect glow on sky was drawn with its lighter variant: the effects of the scene would do more than 4 units".into(),
    ];
    let told = note(&o).unwrap();
    assert!(told.ends_with("; 1 effect stays out at every level to protect the graphics card"), "{told}");
    o.left_out.remove(0);
    let told = note(&o).unwrap();
    assert!(told.ends_with("battery use rise at every level"), "{told}");
}

#[test]
fn a_new_level_is_waited_for_only_where_it_can_be_drawn() {
    let state = |quality: &str, reason: &str, frames: u64, more: serde_json::Value| {
        let mut output = json!({ "width": 64, "height": 32, "kind": "scene", "playing": true, "quality": quality,
            "quality_reason": reason, "frames": frames });
        output.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        std::collections::BTreeMap::from([("DP-1".to_owned(), fixture::output(output))])
    };
    let before = state("q2", "battery", 7, json!({}));
    let waits = |now: &super::Outputs, key: &str, level: &str| pending(now, &before, key, level);
    let (all, own, other) = ("playback.quality", "playback.quality.DP-1", "playback.quality.DP-2");
    assert!(waits(&before, all, "q0") && waits(&before, own, "q0"), "a slow frame still shows the old level");
    assert!(!waits(&state("q0", "user", 7, json!({})), all, "q0"), "the level is taken");
    assert!(!waits(&state("q1", "user", 9, json!({})), all, "q3"), "a scene with a cap drew and stays below");
    assert!(!waits(&before, other, "q0") && !waits(&before, all, "auto") && !waits(&before, own, "none"));
    for idle in [json!({ "playing": false }), json!({ "still_reason": "covered" }), json!({ "quality": "" })]
    {
        assert!(!waits(&state("q2", "battery", 7, idle.clone()), all, "q0"), "{idle}");
    }
    let chosen = state("q1", "user", 7, json!({ "quality_choice": "q1" }));
    assert!(!waits(&chosen, all, "q0"), "a screen with its own level does not follow the general one");
}
