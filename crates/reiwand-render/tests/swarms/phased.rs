use super::Run;
use crate::gpu::renderer;
use serde_json::{Value, json};

fn burst(random: &str, phase: [f32; 2]) -> Value {
    let wave = json!({ "what": "position", "from": "top", "freq": [0.5, 3], "scale": [0, 40], "phase": phase,
        "mask": [1, 0], "random": random });
    json!({ "swing": { "capacity": 300, "seed": 9,
        "emitters": [{ "shape": { "point": [80, 40] }, "bursts": [{ "count": 300 }] }],
        "init": { "life": [100, 100], "speed": [0, 0], "size": [2, 2] },
        "forces": [{ "oscillate": wave }] } })
}

#[test]
fn a_phase_range_of_two_turns_is_loaded_and_drawn_the_same_on_gpu_and_cpu() {
    let Some(r) = renderer() else { return };
    let layers = json!([{ "blend_space": "canvas", "id": "s", "type": "particles", "system": "swing" }]);
    let spread = |random: &str, phase: [f32; 2], gpu: bool| {
        let mut run = Run::new(r, burst(random, phase), layers.clone(), gpu)?;
        for _ in 0..20 {
            run.frame(r, 1.0 / 30.0);
        }
        Some(run.census(r)[0])
    };
    let Some(g) = spread("shared", [0.0, 2.0], true) else { return };
    let c = spread("shared", [0.0, 2.0], false).unwrap();
    for (a, b) in [(g.min[0], c.min[0]), (g.max[0], c.max[0]), (g.mean[0], c.mean[0])] {
        assert!((a - b).abs() < 1.0, "the shader draws as the processor does: gpu {g:?} cpu {c:?}");
    }
    let one = spread("shared", [0.0, 1.0], false).unwrap();
    let moved =
        (c.min[0] - one.min[0]).abs().max((c.max[0] - one.max[0]).abs()).max((c.mean[0] - one.mean[0]).abs());
    assert!(moved > 1.0, "two turns of phase for one draw are another flock than one turn: {c:?} {one:?}");
}
