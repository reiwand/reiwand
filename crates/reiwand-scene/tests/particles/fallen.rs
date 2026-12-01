use super::*;

fn born(s: Json) -> Vec<Particle> {
    run(&scene(s, true), 30, Quality::Q3).particles.into_iter().filter(|p| p.age < p.life).collect()
}

fn falling(depth: f32, seen: bool) -> Json {
    let mut s = with(
        sparks(),
        json!({ "emitters": [{ "shape": { "point": [100, 50] }, "bursts": [{ "count": 4 }] }],
            "init": { "life": [30, 30], "speed": [0, 0], "angle": [0, 0], "size": [2, 2] },
            "forces": [{ "gravity": { "plane": [0, 0], "depth": depth } }], "collide": [] }),
    );
    if seen {
        s["perspective"] = json!({ "focal": 800, "near": 1, "drag": "plane" });
        s["init"]["depth"] = json!([0, 0]);
    }
    s
}

#[test]
fn gravity_in_depth_adds_to_the_depth_speed_before_it_moves_the_particle() {
    let fallen = born(falling(200.0, true));
    assert_eq!(fallen.len(), 4);
    for p in &fallen {
        let dt = p.age / (p.age * 60.0).round();
        let n = (p.age / dt).round();
        assert!((p.depth[1] - 200.0 * n * dt).abs() < 1e-2, "{p:?}");
        assert!((p.depth[0] - 200.0 * dt * dt * n * (n + 1.0) / 2.0).abs() < 1e-2, "{p:?}");
        assert_eq!(p.pos, [100.0, 50.0]);
    }
    let still = born(falling(0.0, true));
    assert!(still.iter().all(|p| p.depth == [0.0, 0.0]));
    let flat = born(falling(200.0, false));
    assert!(flat.iter().all(|p| p.depth == [0.0, 0.0]));
}
