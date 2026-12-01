use super::*;

fn one() -> Value {
    json!({ "capacity": 1, "seed": 2, "emitters": [{ "shape": { "point": [40, 20] }, "bursts": [{ "count": 1 }] }],
        "init": { "life": [100, 100], "speed": [70.710_68, 70.710_68], "angle": [45, 45], "size": [4, 4],
            "color": ["#ffffff", "#ffffff"] } })
}

fn centre(px: &[u8]) -> Option<[f32; 2]> {
    let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
    for y in 0..SIZE.1 {
        for x in 0..SIZE.0 {
            let v = at(px, x, y)[0] as f32;
            if v > 20.0 {
                (sx, sy, n) = (sx + x as f32 * v, sy + y as f32 * v, n + v);
            }
        }
    }
    (n > 0.0).then(|| [sx / n + 0.5, sy / n + 0.5])
}

#[test]
fn a_particle_moves_in_the_step_it_is_born() {
    let Some(r) = renderer() else { return };
    let step = 1.0 / 60.0;
    for gpu in [false, true] {
        let layers = json!([{ "blend_space": "canvas", "id": "p", "type": "particles", "system": "s" }]);
        let Some(mut run) = Run::new(r, json!({ "s": one() }), layers, gpu) else { continue };
        for k in 0..3u32 {
            let seen = centre(&run.frame(r, if k == 0 { 0.0 } else { step })).expect("the particle is drawn");
            let want = 40.0 + 50.0 * step as f32 * (k + 1) as f32;
            let off = (seen[0] - want).abs().max((seen[1] - (want - 20.0)).abs());
            assert!(
                off < 0.3,
                "gpu {gpu}, frame {k}: centre {seen:?}, want {want} (origin + v * (age + step))"
            );
        }
    }
}
