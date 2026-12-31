use super::*;
use image::{Rgba, RgbaImage};

fn hump() -> RgbaImage {
    RgbaImage::from_fn(128, 16, |x, _| {
        let a = 255.0 * (1.0 - (2.0 * (x as f32 + 0.5) / 128.0 - 1.0).abs());
        Rgba([255, 255, 255, a as u8])
    })
}

fn peaks(r: &Renderer, by: &str, scale: f32, gpu: bool) -> Option<Vec<i32>> {
    let rope = json!({ "width": 20, "subdivide": 0, "smooth": false, "uv_scale": scale, "uv_scroll": 0, "uv_by": by });
    let systems = json!({ "s": { "capacity": 64, "seed": 1,
        "emitters": [{ "shape": { "point": [10, 40] }, "rate": 8, "max_per_step": 1 }],
        "init": { "life": [2, 2], "speed": [0, 0], "size": [4, 4], "velocity": [[60, 0], [60, 0]] },
        "render": { "texture": "p", "cutout": [0, 1, 0], "rope": rope } } });
    let layers = json!([{ "id": "s", "type": "particles", "system": "s", "blend": "add" }]);
    let assets = json!({ "p": { "path": "p.png" } });
    let mut run = Run::with(r, (systems, layers, assets), vec![("p", Pixels::new(hump()))], gpu)?;
    run.frame(r, 0.0);
    (0..180).for_each(|_| drop(run.frame(r, 1.0 / 60.0)));
    let peak = |pixels: Vec<u8>| (0..SIZE.0).max_by_key(|x| at(&pixels, *x, 40)[0]).unwrap() as i32;
    Some((0..31).map(|_| peak(run.frame(r, 1.0 / 60.0))).collect())
}

#[test]
fn a_rope_laid_by_life_keeps_its_picture_in_place() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let Some(order) = peaks(r, "order", 1.0 / 15.0, gpu) else { return };
        let life = peaks(r, "life", 1.0, gpu).unwrap();
        let back = |p: &[i32]| p.windows(2).map(|w| w[0] - w[1]).max().unwrap();
        let spread = |p: &[i32]| p.iter().max().unwrap() - p.iter().min().unwrap();
        eprintln!("gpu {gpu}: order {order:?} life {life:?}");
        assert!(back(&order) >= 5, "gpu {gpu}: {order:?}");
        assert!(spread(&life) <= 1 && (life[0] - 70).abs() <= 2, "gpu {gpu}: {life:?}");
    }
}
