use super::fields::system;
use super::*;

fn stroke(tones: [u8; 2]) -> Arc<Pixels> {
    Pixels::new(image::RgbaImage::from_fn(8, 64, |_, y| {
        let v = tones[usize::from((24..40).contains(&y))];
        image::Rgba([v, v, v, 255])
    }))
}

fn rope(r: &Renderer, from: f32, to: f32, at: f32, tones: [u8; 2], gpu: bool) -> Option<Vec<u8>> {
    let between = json!({ "from": [10, at], "to": [150, at], "count": 9, "span": 1, "mode": "repeat",
        "taper": { "position": 0.0, "speed": 0, "size": to / from } });
    let init = json!({ "life": [30, 30], "size": [from, from], "color": ["#ffffff", "#ffffff"] });
    let render =
        json!({ "texture": "pic", "rope": { "width": { "by_size": 1 }, "subdivide": 0, "smooth": false } });
    let mut s = system(json!({ "between": between }), init, json!({ "render": render }));
    s["emitters"][0]["rate"] = json!(0);
    s["emitters"][0]["bursts"] = json!([{ "count": 9 }]);
    let layers = json!([{ "id": "p", "type": "particles", "system": "s", "blend": "add" }]);
    let assets = json!({ "pic": { "path": "pic.png" } });
    let mut run = Run::with(r, (json!({ "s": s }), layers, assets), vec![("pic", stroke(tones))], gpu)?;
    (0..3).map(|_| run.frame(r, 1.0 / 30.0)).last()
}

fn columns(image: &[u8]) -> Vec<u32> {
    (20..140).map(|x| (0..SIZE.1).map(|y| u32::from(at(image, x, y)[1])).sum()).collect()
}

#[test]
fn a_rope_under_a_pixel_reads_the_mean_of_its_texture_across() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        for width in [1.0, 0.9, 0.6, 0.3] {
            let Some(bright) = rope(r, width, width, 40.3, [20, 240], gpu) else { return };
            let even = rope(r, width, width, 40.3, [130, 130], gpu).unwrap();
            let (seen, want) = (columns(&bright), columns(&even));
            assert!(want.iter().all(|v| *v > 15), "gpu {gpu}, {width}: {want:?}");
            let off = seen.iter().zip(&want).filter(|(a, b)| a.abs_diff(**b) > 2).count();
            assert_eq!(off, 0, "gpu {gpu}, {width} px: {seen:?}, not {want:?}");
        }
    }
}

#[test]
fn a_level_rope_has_no_gap_where_it_crosses_one_pixel() {
    let Some(r) = renderer() else { return };
    let mut gaps = Vec::new();
    for (k, gpu) in (0..12).flat_map(|k| [(k, false), (k, true)]) {
        let (from, to) = (1.3 + 0.07 * k as f32, 0.35 + 0.03 * k as f32);
        let Some(image) = rope(r, from, to, 40.0, [255, 255], gpu) else { return };
        let black = columns(&image).iter().filter(|v| **v == 0).count();
        gaps.extend((black > 0).then_some((gpu, from, to, black)));
    }
    assert!(gaps.is_empty(), "{gaps:?}");
}
