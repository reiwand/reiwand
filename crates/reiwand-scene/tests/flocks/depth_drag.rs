use super::*;

fn flown(drag: &str, seconds: f64) -> Particle {
    let system = still(json!({ "capacity": 4, "perspective": { "focal": 500, "near": 1, "drag": drag },
        "init": { "life": [10, 10], "speed": [0, 0], "size": [4, 4], "depth": [0, 0], "depth_speed": [300, 300] },
        "emitters": [{ "shape": { "point": [100, 50] }, "bursts": [{ "count": 1 }] }], "forces": [{ "drag": 2 }] }));
    let mut fly = Fly::of(json!({ "a": system }));
    fly.run(seconds);
    let alive = fly.alive(0);
    assert_eq!(alive.len(), 1, "{alive:?}");
    alive[0]
}

#[test]
fn drag_slows_the_depth_speed_only_when_the_perspective_says_all() {
    for seconds in [0.5, 1.0] {
        let p = flown("all", seconds);
        let fade = (-2.0 * p.age).exp();
        assert!((p.depth[1] - 300.0 * fade).abs() < 300.0 * 0.02, "{seconds}: {p:?}");
        assert!((p.depth[0] - 150.0 * (1.0 - fade)).abs() < 5.0, "{seconds}: {p:?}");
        let flat = flown("plane", seconds);
        assert!(
            flat.depth[1] == 300.0 && (flat.depth[0] - 300.0 * flat.age).abs() < 12.0,
            "{seconds}: {flat:?}"
        );
    }
}
