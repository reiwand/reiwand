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
    let layers = json!([{ "blend_space": "canvas", "id": "a", "type": "particles", "system": "a" }]);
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
    let first = c.iter().position(|n| *n > 1).expect("the burst fires");
    assert_eq!(c[first], 1 + 3, "the parent particle and N children at its birth: {c:?}");
    assert!(c.last().is_some_and(|n| (22..=25).contains(n)), "then 5 a second: {c:?}");
}
