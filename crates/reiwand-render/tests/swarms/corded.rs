use super::fields::system;
use super::*;
use image::{Rgba, RgbaImage};

fn strand(more: Value) -> Value {
    let shape =
        json!({ "between": { "from": [30, 20], "to": [120, 60], "count": 8, "span": 1, "mode": "repeat" } });
    let mut s = system(shape.clone(), json!({ "size": [0, 0] }), more);
    s["emitters"] = json!([{ "shape": shape, "rate": 0, "bursts": [{ "count": 8 }] }]);
    s
}

fn flow(more: Value) -> Value {
    let init = json!({ "life": [2, 2], "speed": [40, 40], "angle": [0, 0], "size": [0, 0] });
    let mut s = system(json!({ "point": [20, 30] }), init, more);
    s["emitters"] = json!([{ "shape": { "point": [20, 30] }, "rate": 30, "max_per_step": 1 }]);
    s
}

fn host(link: Value) -> Value {
    let mut s = system(json!({ "point": [80, 40] }), json!({ "size": [0, 0] }), json!({}));
    s["emitters"] = json!([{ "shape": { "point": [80, 40] }, "rate": 0, "bursts": [{ "count": 1 }] }]);
    s["children"] = json!([{ "system": "s", "on": "static" }]);
    link.as_object().into_iter().flatten().for_each(|(k, v)| s["children"][0][k] = v.clone());
    s
}

fn shot(r: &Renderer, systems: Value, root: &str, gpu: bool) -> Option<Vec<u8>> {
    let strip = RgbaImage::from_fn(32, 4, |x, _| Rgba([255, (x * 8) as u8, 40, 255]));
    let layers = json!([{ "id": "p", "type": "particles", "system": root }]);
    let assets = json!({ "pic": { "path": "pic.png" } });
    let mut run = Run::with(r, (systems, layers, assets), vec![("pic", Pixels::new(strip))], gpu)?;
    run.view.set_particle_trails(r, reiwand_scene::Tier::T3);
    (0..40).map(|_| run.frame(r, 1.0 / 30.0)).last()
}

fn lit(image: &[u8]) -> usize {
    image.chunks(4).filter(|p| p[..3].iter().any(|v| *v >= 128)).count()
}

#[test]
fn a_static_child_draws_the_strip_of_a_root_system_on_both_paths() {
    let Some(r) = renderer() else { return };
    let rope = json!({ "rope": { "width": 6 } });
    let life = json!({ "texture": "pic", "rope": { "width": 9, "subdivide": 2, "uv_by": "life" } });
    let trail = json!({ "rope": { "width": 4 },
        "trail": { "length": 24, "width": 1, "segments": 8, "subdivide": 2, "textured": false, "look": "kept" } });
    let pull = json!([{ "gravity": { "plane": [0, 20], "depth": 0 } }]);
    let mut trailed = flow(json!({ "render": trail, "forces": pull }));
    trailed["init"]["size"] = json!([3, 3]);
    for (name, s) in [
        ("rest", strand(json!({ "render": rope }))),
        ("forces and texture by life", flow(json!({ "render": life, "forces": pull }))),
        ("trail", trailed),
        ("prewarm", flow(json!({ "render": rope, "prewarm": 1 }))),
    ] {
        for gpu in [false, true] {
            let Some(root) = shot(r, json!({ "s": s }), "s", gpu) else { return };
            let child = shot(r, json!({ "h": host(json!({})), "s": s }), "h", gpu).unwrap();
            assert!(lit(&root) > 100, "{name} gpu {gpu}: {}", lit(&root));
            assert!(root == child, "{name} gpu {gpu}: {} and {}", lit(&root), lit(&child));
        }
    }
}

#[test]
fn the_strip_of_a_static_child_is_placed_turned_and_scaled_with_it() {
    let Some(r) = renderer() else { return };
    let child = strand(json!({ "render": { "rope": { "width": 12 } } }));
    let mut root = strand(json!({ "render": { "rope": { "width": 6 } } }));
    root["emitters"][0]["shape"]["between"]["from"] = json!([90, 25]);
    root["emitters"][0]["shape"]["between"]["to"] = json!([70, 70]);
    let link = json!({ "offset": [100, 10], "angle": 90, "scale": 0.5 });
    for gpu in [false, true] {
        let Some(wanted) = shot(r, json!({ "s": root }), "s", gpu) else { return };
        let found = shot(r, json!({ "h": host(link.clone()), "s": child }), "h", gpu).unwrap();
        let off = wanted.iter().zip(&found).filter(|(a, b)| a.abs_diff(**b) > 8).count();
        assert!(lit(&wanted) > 100 && off == 0, "gpu {gpu}: {} {} {off}", lit(&wanted), lit(&found));
    }
}

#[test]
fn a_static_child_below_a_follow_child_draws_one_strip_and_born_children_none() {
    let Some(r) = renderer() else { return };
    let roped = strand(json!({ "render": { "rope": { "width": 6 } } }));
    let mut middle = host(json!({}));
    middle["emitters"][0]["bursts"] = json!([]);
    let mut top = host(json!({ "system": "m", "on": "follow" }));
    top["init"]["life"] = json!([0.5, 0.5]);
    for gpu in [false, true] {
        let Some(root) = shot(r, json!({ "s": roped }), "s", gpu) else { return };
        let deep = shot(r, json!({ "h": top, "m": middle, "s": roped }), "h", gpu).unwrap();
        assert!(root == deep, "gpu {gpu}: {} and {}", lit(&root), lit(&deep));
        for on in ["spawn", "death", "follow"] {
            let mut h = host(json!({ "on": on }));
            let life = if on == "death" { 0.5 } else { 20.0 };
            h["init"]["life"] = json!([life, life]);
            let none = shot(r, json!({ "h": h, "s": roped }), "h", gpu).unwrap();
            assert_eq!(lit(&none), 0, "{on} gpu {gpu}");
        }
    }
}
