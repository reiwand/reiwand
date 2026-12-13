use super::*;

fn dash() -> Value {
    json!({ "capacity": 4, "seed": 5,
        "emitters": [{ "shape": { "point": [60, 40] }, "bursts": [{ "count": 1 }] }],
        "init": { "life": [30, 30], "speed": [30, 30], "angle": [0, 0], "size": [6, 6], "color": ["#ffffff", "#ffffff"] },
        "render": { "stretch": { "mode": "add", "time": 1, "min": 0, "max": 1000 } } })
}

fn lit_x(pixels: &[u8]) -> (f32, f32) {
    let xs: Vec<u32> = (0..SIZE.0).filter(|x| (0..SIZE.1).any(|y| at(pixels, *x, y)[0] > 100)).collect();
    (xs.first().copied().unwrap_or(0) as f32, xs.last().copied().unwrap_or(0) as f32 + 1.0)
}

#[test]
fn a_stretch_is_centred_on_its_particle() {
    let Some(r) = renderer() else { return };
    let layers = json!([{ "id": "s", "type": "particles", "system": "s", "blend": "add" }]);
    for gpu in [false, true] {
        let Some(mut run) = Run::new(r, json!({ "s": dash() }), layers.clone(), gpu) else { return };
        run.frame(r, 0.0);
        let pixels = (0..6).map(|_| run.frame(r, 1.0 / 30.0)).last().unwrap();
        let (x, (lo, hi)) = (run.census(r)[0].mean[0], lit_x(&pixels));
        assert!(((lo + hi) / 2.0 - x).abs() < 1.5, "gpu {gpu}: centred on {x}: {lo}..{hi}");
        assert!((28.0..38.0).contains(&(hi - lo)), "gpu {gpu}: the side and a second of motion: {lo}..{hi}");
    }
}
