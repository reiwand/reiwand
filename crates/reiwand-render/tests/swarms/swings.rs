use super::Run;
use crate::gpu::renderer;
use serde_json::{Value, json};

fn burst(phase: [f32; 2]) -> Value {
    let wave = json!({ "what": "position", "from": "top", "freq": [0.5, 3], "scale": [0, 40], "phase": phase, "mask": [1, 1], "y": 0.6 });
    json!({ "swing": { "capacity": 300, "seed": 9,
        "emitters": [{ "shape": { "point": [80, 40] }, "bursts": [{ "count": 300 }] }],
        "init": { "life": [100, 100], "speed": [0, 0], "size": [2, 2] },
        "forces": [{ "oscillate": wave }] } })
}

#[test]
fn an_oscillation_swings_the_same_on_gpu_and_cpu_with_its_turns_ahead_and_a_phase_range_of_two_turns() {
    let Some(r) = renderer() else { return };
    let layers = json!([{ "id": "s", "type": "particles", "system": "swing" }]);
    let spread = |phase: [f32; 2], gpu: bool| {
        let mut run = Run::new(r, burst(phase), layers.clone(), gpu)?;
        for _ in 0..20 {
            run.frame(r, 1.0 / 30.0);
        }
        Some(run.census(r)[0])
    };
    for phase in [[0.0, 1.0], [0.0, 2.0]] {
        let Some(g) = spread(phase, true) else { return };
        let c = spread(phase, false).unwrap();
        assert!(c.alive == 300 && g.alive == 300, "{g:?} {c:?}");
        assert!(c.max[0] - c.min[0] > 20.0, "the particles swing apart: {c:?}");
        let sides = [(g.min[1], c.min[1]), (g.max[1], c.max[1]), (g.mean[1], c.mean[1])];
        for (a, b) in
            [(g.min[0], c.min[0]), (g.max[0], c.max[0]), (g.mean[0], c.mean[0])].into_iter().chain(sides)
        {
            assert!((a - b).abs() < 1.0, "the shader draws as the processor does: gpu {g:?} cpu {c:?}");
        }
    }
}
