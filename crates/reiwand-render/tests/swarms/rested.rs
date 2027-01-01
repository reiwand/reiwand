use super::fields::system;
use super::*;

const FAR: [f64; 2] = [1920.0, 1120.0];
const PLACES: [[f64; 2]; 3] = [[80.3, 40.7], [79.73, 41.19], [61.27, 33.33]];

fn rope(at: Value, more: Value) -> Value {
    let mut rope = json!({ "width": 24, "subdivide": 4, "smooth": true });
    more.as_object().into_iter().flatten().for_each(|(k, v)| rope[k] = v.clone());
    let init = json!({ "life": [1, 1], "size": [24, 24], "color": ["#ffffff", "#ffffff"] });
    let render = json!({ "rope": rope, "cutout": [0, 1, 0] });
    let point = json!({ "sphere": { "center": [0, 0], "radius": [0, 0, 0], "depth": 0, "inner": 0, "sign": [0, 0, 0], "at": "p0" } });
    let mut s = system(
        point.clone(),
        init,
        json!({ "render": render, "points": [{ "at": at, "space": "local", "angle": 0 }] }),
    );
    s["emitters"] = json!([{ "shape": point, "rate": 15, "max_per_step": 1 }]);
    s
}

fn stops(from: [f64; 2], to: [f64; 2]) -> Value {
    json!({ "keys": [[0, from], [1, to]], "loop": "once", "invert": false })
}

fn shown(r: &Renderer, system: Value, frames: usize, gpu: bool) -> Option<Vec<u8>> {
    let shift = json!({ "position": [80.0 - FAR[0], 40.0 - FAR[1]] });
    let layer = json!({ "id": "p", "type": "particles", "system": "s", "transform": shift });
    let mut run = Run::new(r, json!({ "s": system }), json!([layer]), gpu)?;
    run.view.set_particle_trails(r, reiwand_scene::Tier::T3);
    (0..frames).map(|_| run.frame(r, 1.0 / 30.0)).last()
}

fn far([x, y]: [f64; 2]) -> [f64; 2] {
    [x + FAR[0], y + FAR[1]]
}

fn lit(image: &[u8]) -> Vec<(u32, u32)> {
    let all = (0..SIZE.1).flat_map(|y| (0..SIZE.0).map(move |x| (x, y)));
    all.filter(|(x, y)| at(image, *x, *y) != at(image, 0, 0)).collect()
}

#[test]
fn a_rope_whose_particles_rest_at_one_place_paints_nothing_on_both_paths() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        for place in PLACES {
            for more in [
                json!({}),
                json!({ "smooth": false }),
                json!({ "subdivide": 0 }),
                json!({ "subdivide": 7 }),
                json!({ "width": { "by_size": 1 } }),
            ] {
                let Some(rest) = shown(r, rope(json!(far(place)), more.clone()), 20, gpu) else { return };
                assert_eq!(lit(&rest), [], "gpu {gpu} {place:?} {more}");
            }
        }
    }
}

#[test]
fn a_rope_ends_cleanly_where_its_point_stops_on_both_paths() {
    let Some(r) = renderer() else { return };
    let path = stops(far([20.3, 40.7]), far([120.3, 25.7]));
    for gpu in [false, true] {
        for more in [json!({}), json!({ "smooth": false }), json!({ "width": { "by_size": 1 } })] {
            let Some(moving) = shown(r, rope(path.clone(), more.clone()), 28, gpu) else { return };
            assert!(lit(&moving).len() > 1000, "gpu {gpu} {more}: {}", lit(&moving).len());
            let ended = shown(r, rope(path.clone(), more.clone()), 42, gpu).unwrap();
            let last = lit(&ended).into_iter().map(|(x, _)| x).max().unwrap();
            assert!((119..=123).contains(&last), "gpu {gpu} {more}: the end is folded, up to {last}");
            let gone = shown(r, rope(path.clone(), more.clone()), 75, gpu).unwrap();
            assert_eq!(lit(&gone), [], "gpu {gpu} {more}");
        }
    }
}

#[test]
fn a_long_trail_at_rest_paints_nothing_on_both_paths() {
    let Some(r) = renderer() else { return };
    let trailed = |place: [f64; 2], speed: f64, width: f64| {
        let trail = json!({ "length": 40, "width": width, "segments": 8, "subdivide": 3 });
        let init = json!({ "life": [9, 9], "speed": [speed, speed], "angle": [0, 0], "size": [12, 12] });
        let render = json!({ "trail": trail, "cutout": [0, 1, 0] });
        let mut s = system(json!({ "point": place }), init, json!({ "render": render }));
        s["emitters"] = json!([{ "shape": { "point": place }, "rate": 0, "bursts": [{ "count": 1 }] }]);
        s
    };
    for gpu in [false, true] {
        let Some(moving) = shown(r, trailed(far([20.3, 40.7]), 40.0, 1.0), 50, gpu) else { return };
        assert!(lit(&moving).len() > 200, "gpu {gpu}: a trail is drawn: {}", lit(&moving).len());
        for i in 0..8 {
            let place = [7.31 + 18.519 * f64::from(i), 11.17 + 8.157 * f64::from(i)];
            let rest = shown(r, trailed(far(place), 0.0, 1.0), 50, gpu).unwrap();
            assert_eq!(lit(&rest), [], "gpu {gpu} {place:?}");
        }
    }
}
