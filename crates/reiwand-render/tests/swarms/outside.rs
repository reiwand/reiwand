use super::*;

fn lit(pixels: &[u8]) -> Option<u32> {
    (0..SIZE.0).find(|x| (0..SIZE.1).any(|y| at(pixels, *x, y)[0] > 60))
}

#[test]
fn a_particle_outside_the_box_of_its_moved_layer_is_drawn_where_it_is_on_every_frame() {
    let Some(r) = renderer() else { return };
    let s = json!({ "capacity": 4, "seed": 5,
        "emitters": [{ "shape": { "point": [40, -10] }, "bursts": [{ "count": 1 }] }],
        "init": { "life": [30, 30], "speed": [30, 30], "angle": [0, 0], "size": [6, 6], "color": ["#ffffff", "#ffffff"] } });
    let layers = json!([{ "blend_space": "canvas", "id": "s", "type": "particles", "system": "s", "blend": "add",
        "transform": { "position": [SIZE.0, SIZE.1] } }]);
    for gpu in [false, true] {
        let Some(mut run) = Run::new(r, json!({ "s": s.clone() }), layers.clone(), gpu) else { return };
        run.frame(r, 0.0);
        for _ in 0..2 {
            let pixels = run.frame(r, 0.5);
            let x = run.census(r)[0].mean[0] + SIZE.0 as f32 / 2.0;
            let drawn = lit(&pixels).map(|x| x as f32 + 3.0);
            assert!(
                drawn.is_some_and(|d| (d - x).abs() < 1.5),
                "gpu {gpu}: the particle is at {x} and drawn at {drawn:?}"
            );
        }
    }
}
