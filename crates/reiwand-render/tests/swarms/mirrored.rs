use super::*;

fn dot() -> Value {
    json!({ "capacity": 4, "seed": 5,
        "emitters": [{ "shape": { "point": [40, 20] }, "bursts": [{ "count": 1 }] }],
        "init": { "life": [30, 30], "speed": [0, 0], "angle": [0, 0], "size": [6, 6], "color": ["#ffffff", "#ffffff"] } })
}

fn middle(pixels: &[u8]) -> Option<[f32; 2]> {
    let lit: Vec<[u32; 2]> = (0..SIZE.1)
        .flat_map(|y| (0..SIZE.0).map(move |x| [x, y]))
        .filter(|p| at(pixels, p[0], p[1])[0] > 100)
        .collect();
    let n = lit.len() as f32;
    (n > 0.0).then(|| [0, 1].map(|i| lit.iter().map(|p| p[i] as f32 + 0.5).sum::<f32>() / n))
}

fn drawn(r: &Renderer, transform: Value, gpu: bool) -> Option<Option<[f32; 2]>> {
    let layers = json!([{ "blend_space": "canvas", "id": "s", "type": "particles", "system": "s", "blend": "add",
        "transform": transform }]);
    let mut run = Run::new(r, json!({ "s": dot() }), layers, gpu)?;
    run.frame(r, 0.0);
    let pixels = (0..3).map(|_| run.frame(r, 1.0 / 30.0)).last().unwrap();
    Some(middle(&pixels))
}

#[test]
fn a_negative_scale_draws_a_particle_layer_mirrored_around_its_origin() {
    let Some(r) = renderer() else { return };
    let (w, h) = (SIZE.0 as f32, SIZE.1 as f32);
    for gpu in [false, true] {
        let Some(Some(plain)) = drawn(r, json!({ "scale": [1, 1] }), gpu) else { return };
        assert!((plain[0] - 40.0).abs() < 1.0 && (plain[1] - 20.0).abs() < 1.0, "gpu {gpu}: {plain:?}");
        let flipped = drawn(r, json!({ "scale": [1, -1] }), gpu).unwrap().expect("drawn upside down");
        assert!(
            (flipped[0] - 40.0).abs() < 1.0 && (flipped[1] - (h - 20.0)).abs() < 1.0,
            "gpu {gpu}: {flipped:?}"
        );
        let turned = drawn(r, json!({ "scale": [-1, 1] }), gpu).unwrap().expect("drawn left to right");
        assert!(
            (turned[0] - (w - 40.0)).abs() < 1.0 && (turned[1] - 20.0).abs() < 1.0,
            "gpu {gpu}: {turned:?}"
        );
        let corner = json!({ "scale": [1, -1], "origin": [0, 0], "position": [0, 40] });
        let held = drawn(r, corner, gpu).unwrap().expect("drawn around the corner of its box");
        assert!((held[0] - 40.0).abs() < 1.0 && (held[1] - 20.0).abs() < 1.0, "gpu {gpu}: {held:?}");
        let away = json!({ "scale": [1, -1], "origin": [0, 0], "position": [0, 0] });
        assert_eq!(drawn(r, away, gpu).unwrap(), None, "gpu {gpu}: mirrored above the canvas, out of sight");
    }
}
