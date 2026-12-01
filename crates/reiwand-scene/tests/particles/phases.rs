use super::*;

fn waved(phase: [f32; 2], random: &str) -> Vec<Issue> {
    let wave = json!({ "oscillate": { "what": "alpha", "from": "top", "freq": [1, 2], "scale": [0, 1],
        "phase": phase, "mask": [0, 1], "random": random } });
    issues(with(sparks(), json!({ "forces": [wave] })))
}

#[test]
fn a_phase_range_may_span_many_turns_and_run_backwards_with_either_draw() {
    for random in ["shared", "separate"] {
        for phase in [[0.0, 1.0], [0.0, 2.0], [-1.0, 1.0], [-40.0, 40.0], [0.0, 39.5], [3.0, 3.0]] {
            let found = waved(phase, random);
            assert!(found.is_empty(), "{random} {phase:?}: {found:?}");
        }
    }
}

#[test]
fn a_phase_beyond_forty_either_way_is_refused_with_its_path() {
    for random in ["shared", "separate"] {
        for phase in [[0.0, 40.5], [-40.5, 0.0], [0.0, 1e6]] {
            let found = waved(phase, random);
            assert!(
                found
                    .iter()
                    .any(|i| matches!(i, Issue::Range { path, .. } if path.ends_with("oscillate/phase"))),
                "{random} {phase:?}: {found:?}"
            );
        }
    }
}
