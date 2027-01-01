use super::*;

fn linear(c: u8) -> f32 {
    ((f32::from(c) / 255.0 + 0.055) / 1.055).powf(2.4)
}

fn light(r: &Renderer, size: f32, spot: [f32; 2], gpu: bool) -> Option<f32> {
    let dot = json!({ "capacity": 4, "seed": 5,
        "emitters": [{ "shape": { "point": spot }, "bursts": [{ "count": 1 }] }],
        "init": { "life": [30, 30], "speed": [0, 0], "size": [size, size], "color": ["#ffffff", "#ffffff"] } });
    let layers = json!([{ "id": "s", "type": "particles", "system": "s", "blend": "add" }]);
    let mut run = Run::new(r, json!({ "s": dot }), layers, gpu)?;
    run.frame(r, 0.0);
    let pixels = (0..3).map(|_| run.frame(r, 1.0 / 30.0)).last().unwrap();
    Some(
        (37..44).flat_map(|y| (77..84).map(move |x| (x, y))).map(|(x, y)| linear(at(&pixels, x, y)[0])).sum(),
    )
}

#[test]
fn a_particle_under_a_pixel_leaves_light_by_its_area() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let Some(one) = light(r, 1.0, [80.5, 40.5], gpu) else { return };
        let half = light(r, 0.5, [80.5, 40.5], gpu).unwrap();
        let edge = light(r, 0.5, [80.0, 40.0], gpu).unwrap();
        assert!(one > 0.9, "gpu {gpu}: a one pixel particle lights its pixel: {one}");
        assert!(
            (half / one - 0.25).abs() < 0.05,
            "gpu {gpu}: half a pixel leaves a quarter: {half} of {one}"
        );
        assert!(
            (edge / one - 0.25).abs() < 0.05,
            "gpu {gpu}: off the centre it shows as much: {edge} of {one}"
        );
    }
}

const DOTS: usize = 24;

fn soft(side: u32, tones: [[u8; 3]; 2]) -> Arc<Pixels> {
    let sheet = image::RgbaImage::from_fn(side * 2, side, |x, y| {
        let [r, g, b] = tones[(x / side) as usize];
        let far = |v: u32| (f64::from(v) + 0.5) / f64::from(side) * 2.0 - 1.0;
        let edge = (1.0 - far(x % side).hypot(far(y))).max(0.0);
        image::Rgba([r, g, b, (255.0 * edge * edge).round() as u8])
    });
    Pixels::new(sheet)
}

fn dots(r: &Renderer, init: Value, render: Value, tones: [[u8; 3]; 2], gpu: bool) -> Option<Vec<Vec<u8>>> {
    let mut all = json!({ "life": [30, 30], "speed": [0, 0], "color": ["#ffffff", "#ffffff"] });
    all.as_object_mut().unwrap().extend(init.as_object().unwrap().clone());
    let mut look = json!({ "texture": "dot", "frames": "random" });
    look.as_object_mut().unwrap().extend(render.as_object().unwrap().clone());
    let system = json!({ "capacity": 64, "seed": 9, "render": look, "init": all,
        "emitters": [{ "shape": { "box": { "from": [4, 4], "to": [156, 76] } }, "bursts": [{ "count": DOTS }] }] });
    let layers = json!([{ "id": "s", "type": "particles", "system": "s", "blend": "add" }]);
    let assets = json!({ "dot": { "path": "dot.png", "atlas": [1, 2] } });
    let images = vec![("dot", soft(64, tones))];
    let mut run = Run::with(r, (json!({ "s": system }), layers, assets), images, gpu)?;
    run.frame(r, 0.0);
    Some((0..6).map(|_| run.frame(r, 0.05)).collect())
}

fn lit(frame: &[u8]) -> Vec<[u8; 3]> {
    (0..SIZE.1)
        .flat_map(|y| (0..SIZE.0).map(move |x| (x, y)))
        .map(|(x, y)| at(frame, x, y))
        .filter(|c| *c != [0; 3])
        .collect()
}

const WHITE: [[u8; 3]; 2] = [[255; 3]; 2];

#[test]
fn a_soft_dot_under_a_pixel_gives_its_mean_by_its_area_wherever_it_sits() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let shown = |size: f32, speed: f32| {
            let init = json!({ "size": [size, size], "speed": [speed, speed], "angle": [0, 360] });
            dots(r, init, json!({}), WHITE, gpu)
        };
        let Some(one) = shown(1.0, 0.0) else { return };
        let mut at_one: Vec<u8> = lit(&one[5]).iter().map(|c| c[0]).collect();
        assert_eq!(at_one.len(), DOTS, "gpu {gpu}: dots of one pixel");
        at_one.sort_unstable();
        let mean = linear(at_one[DOTS / 2]);
        for (size, speed) in [(0.999f32, 0.0), (0.9, 0.0), (0.6, 0.0), (0.9, 6.0)] {
            for (n, frame) in shown(size, speed).unwrap().iter().enumerate() {
                let found = lit(frame);
                assert_eq!(found.len(), DOTS, "gpu {gpu}: size {size} speed {speed} frame {n}");
                let wanted = mean * size * size;
                let off = found.iter().find(|c| (linear(c[0]) - wanted).abs() > 0.004);
                assert!(off.is_none(), "gpu {gpu}: size {size}: {off:?}, not {wanted}");
            }
        }
    }
}

fn groups(frame: &[u8]) -> usize {
    let on = |x: u32, y: u32| x < SIZE.0 && y < SIZE.1 && at(frame, x, y) != [0; 3];
    let first = |x: u32, y: u32| {
        let (left, up) = (x.wrapping_sub(1), y.wrapping_sub(1));
        on(x, y) && ![(left, y), (left, up), (x, up), (x + 1, up)].iter().any(|(a, b)| on(*a, *b))
    };
    (0..SIZE.1).flat_map(|y| (0..SIZE.0).map(move |x| (x, y))).filter(|(x, y)| first(*x, *y)).count()
}

#[test]
fn a_turned_dot_under_a_pixel_is_never_lost() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        for cutout in [json!(null), json!([0, 1, 1])] {
            let shown = |turn: u32| {
                let init = json!({ "size": [0.9, 0.9], "rotation": [turn, turn] });
                dots(r, init, json!({ "cutout": cutout }), WHITE, gpu).map(|f| groups(&f[5]))
            };
            let Some(flat) = shown(0) else { return };
            assert!(flat + 2 >= DOTS, "gpu {gpu}, cutout {cutout}: {flat} dots apart");
            assert_eq!(shown(45), Some(flat), "gpu {gpu}, cutout {cutout}: turned dots are lost");
        }
    }
}

#[test]
fn a_frame_of_a_sheet_under_a_pixel_reads_its_own_mean() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let shown = |tones| dots(r, json!({ "size": [0.9, 0.9] }), json!({}), tones, gpu);
        let Some(white) = shown(WHITE) else { return };
        let wanted = lit(&white[5])[0][0];
        assert!(linear(wanted) < 0.2, "gpu {gpu}: a soft dot reads its middle: {wanted}");
        let found = lit(&shown([[255, 0, 0], [0, 0, 255]]).unwrap()[5]);
        assert_eq!(found.len(), DOTS, "gpu {gpu}");
        let own = |c: &[u8; 3]| [[wanted, 0, 0], [0, 0, wanted]].contains(c);
        assert!(found.iter().all(own), "gpu {gpu}: frames mix, or are not {wanted}: {found:?}");
    }
}
