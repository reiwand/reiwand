use super::Run;
use crate::gpu::renderer;
use serde_json::json;

#[test]
fn a_follow_child_is_born_on_the_same_steps_on_gpu_and_cpu() {
    let Some(r) = renderer() else { return };
    let systems = json!({
        "a": { "capacity": 4, "seed": 3, "emitters": [{ "shape": { "point": [80, 40] }, "bursts": [{ "count": 1 }] }],
            "init": { "life": [100, 100], "speed": [0, 0], "size": [2, 2] },
            "children": [{ "system": "b", "on": "follow" }] },
        "b": { "capacity": 200, "seed": 4,
            "emitters": [{ "shape": { "point": [0, 0] }, "rate": 5, "bursts": [{ "count": 3 }] }],
            "init": { "life": [100, 100], "speed": [0, 0], "size": [2, 2] } }
    });
    let layers = json!([{ "id": "a", "type": "particles", "system": "a" }]);
    let counts = |gpu: bool| {
        let mut run = Run::new(r, systems.clone(), layers.clone(), gpu)?;
        Some(
            (0..240)
                .map(|_| {
                    run.frame(r, 1.0 / 60.0);
                    run.census(r)[0].alive
                })
                .collect::<Vec<_>>(),
        )
    };
    let Some(g) = counts(true) else { return };
    let c = counts(false).unwrap();
    assert_eq!(g, c, "the shader counts births as the processor does");
    let first = c.iter().position(|n| *n > 0).expect("the particle is born");
    assert_eq!(c[first], 1 + 3, "the parent particle and N children at its birth: {c:?}");
    assert!(c.last().is_some_and(|n| (22..=25).contains(n)), "then 5 a second: {c:?}");
}

#[test]
fn the_trail_and_the_burst_are_seen_with_each_particle_on_gpu_and_cpu() {
    let Some(r) = renderer() else { return };
    let tail = |burst: u32, children: serde_json::Value| {
        json!({ "capacity": 3000, "seed": 4, "children": children,
            "emitters": [{ "shape": { "point": [0, 0] }, "rate": 20, "bursts": [{ "count": burst }] }],
            "init": { "life": [100, 100], "speed": [0, 0], "size": [2, 2] } })
    };
    let layers = json!([{ "id": "a", "type": "particles", "system": "a" }]);
    for (rate, capacity, prewarm) in [(7, 6, 0), (200, 3, 0), (7, 6, 1)] {
        let systems = json!({
            "a": { "capacity": capacity, "seed": 3, "prewarm": prewarm,
                "emitters": [{ "shape": { "point": [80, 40] }, "rate": rate }],
                "init": { "life": [0.5, 0.9], "speed": [30, 60], "size": [2, 2] },
                "children": [{ "system": "b", "on": "follow", "prewarm_each": 0.26 }] },
            "b": tail(2, json!([{ "system": "c", "on": "follow", "prewarm_each": 0.1 }])),
            "c": tail(1, json!([])),
        });
        let counts = |gpu: bool| {
            let mut run = Run::new(r, systems.clone(), layers.clone(), gpu)?;
            Some(
                (0..90)
                    .map(|_| {
                        run.frame(r, 1.0 / 30.0);
                        run.census(r)[0].alive
                    })
                    .collect::<Vec<_>>(),
            )
        };
        let Some(g) = counts(true) else { return };
        let c = counts(false).unwrap();
        assert_eq!(g, c, "the same births on both paths with rate {rate} and prewarm {prewarm}");
        let first = *c.iter().find(|n| **n > 0).expect("a particle is born");
        assert!(first > 7, "the particle, its 7 and theirs at once: {c:?}");
    }
}
