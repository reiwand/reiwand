use super::Run;
use crate::gpu::renderer;
use serde_json::{Value, json};

fn burst(number: &str, y: Value, from: &str) -> Value {
    let wave = json!({ "what": "position", "from": "top", "freq": [0.5, 3], "scale": [0, 40], "phase": [0, 30],
        "mask": [1, 1], "random": "shared", "number": number, "y": y, "counted_from": from });
    json!({ "swing": { "capacity": 300, "seed": 9,
        "emitters": [{ "shape": { "point": [80, 40] }, "bursts": [{ "count": 300 }] }],
        "init": { "life": [100, 100], "speed": [0, 0], "size": [2, 2] },
        "forces": [{ "oscillate": wave }] } })
}

#[test]
fn a_sway_on_the_own_number_with_a_y_lead_agrees_on_gpu_and_cpu() {
    let Some(r) = renderer() else { return };
    let layers = json!([{ "blend_space": "canvas", "id": "s", "type": "particles", "system": "swing" }]);
    let spread = |system: Value, gpu: bool| {
        let mut run = Run::new(r, system, layers.clone(), gpu)?;
        for _ in 0..20 {
            run.frame(r, 1.0 / 30.0);
        }
        Some(run.census(r)[0])
    };
    let own = || burst("particle", json!({ "lead": 3 }), "one_step_before_birth");
    let Some(g) = spread(own(), true) else { return };
    let c = spread(own(), false).unwrap();
    let today = spread(burst("force", json!("quarter_turn"), "birth"), false).unwrap();
    assert!(c.alive == 300 && g.alive == 300, "{g:?} {c:?}");
    for k in 0..2 {
        for (a, b) in [(g.min[k], c.min[k]), (g.max[k], c.max[k]), (g.mean[k], c.mean[k])] {
            assert!((a - b).abs() < 1.0, "the shader sways as the processor does: gpu {g:?} cpu {c:?}");
        }
    }
    let moved = (c.mean[1] - today.mean[1]).abs().max((c.min[1] - today.min[1]).abs());
    assert!(moved > 3.0, "the own number and the lead give another sway: {c:?} {today:?}");
}
