use super::*;

const DAYS: f64 = 265_001.0;

fn moving() -> Vec<(&'static str, Value)> {
    vec![
        ("caustics", json!({ "speed": 2, "strength": 2 })),
        ("clouds", json!({ "speed": [30, 8], "size": 24 })),
        ("displace", json!({ "scroll": [0.5, 0.3], "strength": 32 })),
        ("fire", json!({ "strength": 32 })),
        ("flow", json!({ "strength": 64, "speed": 1 })),
        ("god_rays", json!({ "noise": 1, "threshold": 0.2 })),
        ("light_shafts", json!({ "speed": 1 })),
        ("pulse", json!({})),
        ("pulse", json!({ "noise": 1, "noise_speed": 3 })),
        ("reflection", json!({ "amplitude": 16 })),
        ("scroll", json!({ "speed": [0.5, -0.2] })),
        ("shake", json!({ "strength": 32, "noise": 0.5 })),
        ("shake", json!({ "strength": 32, "motion": 1 })),
        ("shine", json!({ "intensity": 1, "gap": 0, "width": 0.6, "softness": 1 })),
        ("spin", json!({ "speed": 90 })),
        ("sway", json!({ "amplitude": 16 })),
        ("sway", json!({ "amplitude": 16, "foliage": true })),
        ("sway", json!({ "swing": true, "angle": 30, "double": true })),
        ("water_rings", json!({ "amplitude": 16 })),
        ("waves", json!({ "amplitude": 16 })),
    ]
}

fn paced() -> Vec<(&'static str, Value)> {
    vec![
        ("electric", json!({})),
        ("film_grain", json!({ "amount": 0.5, "fps": 24 })),
        ("glitch", json!({ "bursts": 10, "length": 0.1, "threshold": 0 })),
        ("glitter", json!({ "density": 0.5, "speed": 8 })),
        ("iris", json!({ "range": 16, "rate": 4 })),
        ("vhs", json!({ "strength": 2, "artifacts": 3 })),
    ]
}

fn steps(run: &mut Run, start: f64, fps: f64) -> Vec<f32> {
    run.runtime.seek(start);
    let mut shots = vec![run.shot()];
    for _ in 0..40 {
        run.runtime.advance(1.0 / fps);
        shots.push(run.shot());
    }
    shots.windows(2).map(|w| w[0].diff(&w[1])).collect()
}

fn still(steps: &[f32]) -> usize {
    steps.iter().filter(|s| **s == 0.0).count()
}

#[test]
fn built_in_effects_move_after_days_as_in_the_first_minute() {
    for (id, params) in moving() {
        let Some(mut run) = Fx::new(id, params.clone()).input(ramp()).run() else { return };
        let (first, late) = (steps(&mut run, 1.0, 60.0), steps(&mut run, DAYS, 60.0));
        assert!(still(&late) <= still(&first) + 4, "{id} {params} stands still: {late:?}, at first {first:?}");
        let most = |s: &[f32]| s.iter().copied().fold(0.0, f32::max);
        assert!(most(&late) < most(&first) * 2.5 + 1.0, "{id} {params} jumps: {late:?}, at first {first:?}");
    }
}

#[test]
fn effects_that_change_by_steps_keep_their_pace_after_days() {
    for (id, params) in paced() {
        let Some(mut run) = Fx::new(id, params.clone()).input(ramp()).run() else { return };
        let (first, late) = (steps(&mut run, 1.0, 30.0), steps(&mut run, DAYS, 30.0));
        let gap = still(&first).abs_diff(still(&late));
        assert!(gap <= 8, "{id} {params} changed its pace: {late:?}, at first {first:?}");
    }
}

#[test]
fn moving_noise_does_not_jump_where_its_lattice_starts_again() {
    let cases = [
        ("light_shafts", json!({ "speed": 8 }), 2048.0),
        ("god_rays", json!({ "noise": 1, "threshold": 0.2 }), 16_384.0 / 1.7),
        ("shake", json!({ "strength": 32, "speed": 8 }), 2048.0),
        ("clouds", json!({ "speed": [0, 64], "size": 8 }), 2048.0),
    ];
    for (id, params, at) in cases {
        let Some(mut run) = Fx::new(id, params.clone()).input(ramp()).run() else { return };
        let before = steps(&mut run, at - 4.0, 240.0);
        let across = steps(&mut run, at - 20.0 / 240.0, 240.0);
        let most = |s: &[f32]| s.iter().copied().fold(0.0, f32::max);
        assert!(most(&across) < most(&before) * 3.0 + 1.0, "{id} {params}: {across:?}, before {before:?}");
    }
}
