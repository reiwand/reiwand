use super::*;

fn ratios(law: &str) -> [f32; 2] {
    let system = still(json!({ "capacity": 4, "drag_law": law,
        "perspective": { "focal": 500, "near": 1, "drag": "all" },
        "init": { "life": [10, 10], "speed": [0, 0], "size": [4, 4], "velocity": [[120, 0], [120, 0]],
            "depth": [0, 0], "depth_speed": [300, 300] },
        "emitters": [{ "shape": { "point": [100, 50] }, "bursts": [{ "count": 1 }] }], "forces": [{ "drag": 2 }] }));
    let mut fly = Fly::of(json!({ "a": system }));
    fly.run(0.5);
    let before = fly.alive(0)[0];
    fly.frame(1.0 / 30.0);
    let after = fly.alive(0)[0];
    [after.vel[0] / before.vel[0], after.depth[1] / before.depth[1]]
}

#[test]
fn the_drag_law_sets_how_much_speed_each_step_keeps() {
    let step = 1.0f32 / 60.0;
    let linear = (1.0 - 2.0 * step).powi(2);
    let exponential = (-2.0 * step * 2.0).exp();
    for (law, want) in [("linear", linear), ("exponential", exponential)] {
        let got = ratios(law);
        assert!(got.iter().all(|r| (r - want).abs() < 1e-5), "{law}: {got:?} not {want}");
    }
}

#[test]
fn a_linear_drag_moves_before_it_slows() {
    let system = still(json!({ "capacity": 4, "drag_law": "linear",
        "init": { "life": [10, 10], "speed": [0, 0], "size": [4, 4], "velocity": [[120, 0], [120, 0]] },
        "emitters": [{ "shape": { "point": [100, 50] }, "bursts": [{ "count": 1 }] }], "forces": [{ "drag": 2 }] }));
    let mut fly = Fly::of(json!({ "a": system }));
    fly.run(0.5);
    let before = fly.alive(0)[0];
    fly.frame(1.0 / 60.0);
    let after = fly.alive(0)[0];
    let moved = after.pos[0] - before.pos[0];
    assert!((moved - before.vel[0] / 60.0).abs() < 1e-3, "{moved} with {before:?}");
}
