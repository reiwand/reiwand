use super::*;

fn waved(phase: [f32; 2]) -> Vec<Issue> {
    let wave = json!({ "oscillate": { "what": "alpha", "from": "top", "freq": [1, 2], "scale": [0, 1],
        "phase": phase, "mask": [0, 1], "y": 0.25 } });
    issues(with(sparks(), json!({ "forces": [wave] })))
}

#[test]
fn a_phase_range_may_span_many_turns_and_run_backwards() {
    for phase in [[0.0, 1.0], [0.0, 2.0], [-1.0, 1.0], [-40.0, 40.0], [0.0, 39.5], [3.0, 3.0]] {
        let found = waved(phase);
        assert!(found.is_empty(), "{phase:?}: {found:?}");
    }
}

#[test]
fn a_phase_beyond_forty_either_way_is_refused_with_its_path() {
    for phase in [[0.0, 40.5], [-40.5, 0.0], [0.0, 1e6]] {
        let found = waved(phase);
        let named = |i: &Issue| matches!(i, Issue::Range { path, .. } if path.ends_with("oscillate/phase"));
        assert!(found.iter().any(named), "{phase:?}: {found:?}");
    }
}

#[test]
fn the_turns_ahead_of_a_sway_stay_within_one_turn() {
    for (y, fine) in [(0.0, true), (0.25, true), (1.0, true), (1.5, false), (-0.1, false)] {
        let wave = json!({ "oscillate": { "what": "position", "from": "top", "freq": [1, 2], "scale": [0, 1],
            "phase": [0, 0], "mask": [1, 1], "y": y } });
        let found = issues(with(sparks(), json!({ "forces": [wave] })));
        let named = |i: &Issue| matches!(i, Issue::Range { path, .. } if path.ends_with("oscillate/y"));
        assert_eq!(found.iter().any(named), !fine, "{y}: {found:?}");
    }
}
