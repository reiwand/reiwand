use super::*;

fn swung(y: f32) -> [f32; 2] {
    let wave = json!({ "what": "position", "from": "top", "freq": [1, 1], "scale": [10, 10], "phase": [0, 0],
        "mask": [1, 1], "y": y });
    let system = still(json!({ "capacity": 4, "init": { "life": [10, 10], "speed": [0, 0], "size": [4, 4] },
        "emitters": [{ "shape": { "point": [100, 50] }, "bursts": [{ "count": 1 }] }],
        "forces": [{ "oscillate": wave }] }));
    let mut fly = Fly::of(json!({ "a": system }));
    fly.run(0.125);
    let alive = fly.alive(0);
    assert_eq!(alive.len(), 1, "{alive:?}");
    [alive[0].pos[0] - 100.0, alive[0].pos[1] - 50.0]
}

#[test]
fn up_and_down_runs_the_turns_ahead_that_the_sway_states() {
    let [x, circle] = swung(0.25);
    let age = (x / 10.0).asin() / std::f32::consts::TAU;
    assert!((0.1..0.15).contains(&age), "the particle swung for {age} s");
    let turn = |t: f32| (std::f32::consts::TAU * t).sin();
    assert!((circle - 10.0 * (turn(age + 0.25) - 1.0)).abs() < 0.05, "a quarter turn ahead: {circle}");
    let [across, line] = swung(0.0);
    assert!((across - x).abs() < 1e-3 && (line - x).abs() < 0.05, "no turn ahead is a diagonal: {line} {x}");
    let [_, back] = swung(0.5);
    assert!((back + x).abs() < 0.05, "half a turn ahead is the other diagonal: {back} {x}");
}
