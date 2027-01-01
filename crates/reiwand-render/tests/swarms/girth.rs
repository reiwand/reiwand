use super::fields::system;
use super::*;

fn line(shape: Value, rope: Value, more: Value) -> Value {
    let init = json!({ "life": [4, 4], "size": [16, 16], "color": ["#ffffff", "#ffffff"] });
    let mut between = json!({ "from": [10, 40], "to": [150, 40], "count": 15, "span": 1, "mode": "repeat" });
    shape.as_object().into_iter().flatten().for_each(|(k, v)| between[k] = v.clone());
    let render = json!({ "rope": rope, "cutout": [0, 1, 0] });
    let mut s = system(json!({ "between": between }), init, json!({ "render": render }));
    s["emitters"][0]["rate"] = json!(0);
    s["emitters"][0]["bursts"] = json!([{ "count": 15 }]);
    more.as_object().into_iter().flatten().for_each(|(k, v)| match v.as_object() {
        Some(inner) if s[k].is_object() => inner.iter().for_each(|(i, v)| s[k][i] = v.clone()),
        _ => s[k] = v.clone(),
    });
    s
}

fn by(size: f64) -> Value {
    json!({ "width": { "by_size": size }, "subdivide": 0, "smooth": false })
}

fn taper(size: f64) -> Value {
    json!({ "taper": { "position": 0.5, "speed": 0, "size": size } })
}

fn ran(r: &Renderer, systems: Value, layer: Value, frames: usize, gpu: bool) -> Option<(Run, Vec<u8>)> {
    let mut shown = json!({ "id": "p", "type": "particles", "system": "s" });
    layer.as_object().into_iter().flatten().for_each(|(k, v)| shown[k] = v.clone());
    let mut run = Run::new(r, systems, json!([shown]), gpu)?;
    let image = (0..frames).map(|_| run.frame(r, 1.0 / 30.0)).last()?;
    Some((run, image))
}

fn tall(image: &[u8], x: u32) -> usize {
    (0..SIZE.1).filter(|y| at(image, x, *y)[0] > 127).count()
}

fn sides(r: &Renderer, run: &Run, part: usize) -> Vec<(f32, f32)> {
    let rope = r.strands(&run.view).unwrap().swap_remove(part).0;
    let all = r.particles(&run.view).unwrap().remove(0).1.swap_remove(part);
    let mut alive: Vec<_> = all.into_iter().filter(|p| p.age < p.life).collect();
    alive.sort_by_key(|p| std::cmp::Reverse(p.id));
    let drawn = rope.iter().take_while(|s| s[7] > 0.5).map(|s| s[2].hypot(s[3]) * s[5]);
    assert_eq!(drawn.clone().count(), alive.len(), "one point for each particle");
    drawn.zip(alive.iter().map(|p| p.size * p.look[1])).collect()
}

#[test]
fn a_rope_by_size_is_as_wide_as_each_of_its_particles_on_both_paths() {
    let Some(r) = renderer() else { return };
    let flowing = json!([{ "shape": { "between": { "from": [10, 40], "to": [150, 40], "count": 10, "mode": "mirror",
        "taper": { "position": 0.5, "speed": 0, "size": 0.1 } } }, "rate": 20, "max_per_step": 1 }]);
    let shrink = json!([{ "remap": { "input": "random", "in": [0, 1], "output": "size", "out": [2, 9], "op": "set" } }]);
    let far = json!({ "remap": [{ "input": "distance:p0", "in": [0, 80], "clamp_in": true, "output": "size", "out": [0, 1], "op": "mul" }] });
    let sway =
        json!([{ "oscillate": { "what": "size", "freq": [1, 2], "scale": [0.3, 0.9], "phase": [0, 1] } }]);
    for (name, s) in [
        ("random sizes", line(json!({}), by(1.0), json!({ "init": { "size": [3, 20] } }))),
        ("taper", line(taper(0.1), by(1.0), json!({}))),
        (
            "mirror that never stops",
            line(json!({}), by(1.0), json!({ "emitters": flowing, "init": { "size": [6, 18] } })),
        ),
        ("remap at birth", line(json!({}), by(1.0), json!({ "init": far, "points": [{ "at": [150, 40] }] }))),
        ("remap while it lives", line(json!({}), by(1.0), json!({ "forces": shrink }))),
        ("oscillate", line(json!({}), by(1.0), json!({ "forces": sway }))),
    ] {
        for gpu in [false, true] {
            let Some((run, _)) = ran(r, json!({ "s": s }), json!({}), 40, gpu) else { return };
            let found = sides(r, &run, 0);
            assert!(found.len() > 9, "{name} gpu {gpu}: {}", found.len());
            let (lo, hi) = found.iter().fold((f32::MAX, 0.0f32), |(l, h), (_, p)| (l.min(*p), h.max(*p)));
            assert!(hi - lo > 1.0, "{name} gpu {gpu}: the sizes differ, {lo} to {hi}");
            assert!(found.iter().all(|(w, p)| (w - p).abs() < 2e-3), "{name} gpu {gpu}: {found:?}");
        }
    }
}

#[test]
fn a_taper_narrows_a_rope_by_size_to_a_point_and_leaves_one_in_pixels_alone() {
    let Some(r) = renderer() else { return };
    let fixed = json!({ "width": 16, "subdivide": 0, "smooth": false });
    let half = json!({ "render": { "rope": by(1.0), "size_over_life": [[0, 0.5], [1, 0.5]] } });
    let scaled = json!({ "instance": { "size": 0.5, "points": [] } });
    for gpu in [false, true] {
        let tall_at = |s: Value, layer: Value| {
            let image = ran(r, json!({ "s": s }), layer, 4, gpu)?.1;
            Some([12, 80, 147].map(|x| tall(&image, x)))
        };
        let Some(plain) = tall_at(line(json!({}), fixed.clone(), json!({})), json!({})) else { return };
        let near = |found: [usize; 3], wanted: [usize; 3], name: &str| {
            let ok = found.iter().zip(wanted).all(|(a, b)| a.abs_diff(b) <= 1);
            assert!(ok, "{name} gpu {gpu}: {found:?}, wanted {wanted:?}");
        };
        let full = plain[1];
        assert!(full >= 12, "gpu {gpu}: {plain:?}");
        let run = |s, l| tall_at(s, l).unwrap();
        assert_eq!(run(line(taper(0.0), fixed.clone(), json!({})), json!({})), plain, "pixels gpu {gpu}");
        near(run(line(json!({}), by(1.0), json!({})), json!({})), plain, "no taper");
        near(run(line(taper(0.0), by(1.0), json!({})), json!({})), [1, full, 1], "taper");
        near(run(line(json!({}), by(0.5), json!({})), json!({})), [full / 2; 3], "half the size");
        near(run(line(json!({}), by(1.0), half.clone()), json!({})), [full / 2; 3], "size over life");
        near(run(line(json!({}), by(1.0), json!({})), scaled.clone()), [full / 2; 3], "instance");
    }
}

#[test]
fn a_rope_by_size_under_a_pixel_fades_without_gaps() {
    let Some(r) = renderer() else { return };
    let corners = json!([{ "shape": { "between": { "from": [10, 20], "to": [150, 66], "count": 12, "mode": "repeat" } },
        "rate": 0, "bursts": [{ "count": 12 }] }]);
    let bent = json!({ "emitters": corners, "init": { "size": [0.3, 0.3], "radial": [0, 0],
        "offset_noise": { "distance": 9, "scale": 3, "octaves": 2, "noise_scale": 4, "noise_speed": 0, "sign": [0, 0] } } });
    for (name, more) in [("level", json!({ "init": { "size": [0.3, 0.3] } })), ("bent", bent)] {
        for gpu in [false, true] {
            let s = line(json!({}), by(1.0), more.clone());
            let Some((run, image)) = ran(r, json!({ "s": s }), json!({}), 4, gpu) else { return };
            let points: Vec<_> = r.strands(&run.view).unwrap().swap_remove(0).0;
            let drawn: Vec<_> = points.into_iter().take_while(|s| s[7] > 0.5).collect();
            for w in drawn.windows(2) {
                for t in 1..20 {
                    let [x, y] = [0, 1].map(|i| w[0][i] + (w[1][i] - w[0][i]) * t as f32 / 20.0);
                    let near = |dx: i32, dy: i32| {
                        at(&image, (x as i32 + dx).clamp(0, 159) as u32, (y as i32 + dy).clamp(0, 79) as u32)
                            [0]
                    };
                    let most =
                        (-1..2).flat_map(|i| (-1..2).map(move |j| (i, j))).map(|(i, j)| near(i, j)).max();
                    assert!(most.is_some_and(|m| m > 20), "{name} gpu {gpu}: a gap at {x} {y}");
                }
            }
            assert!(image.chunks(4).all(|p| p[2] < 170), "{name} gpu {gpu}: it fades");
        }
    }
}

#[test]
fn static_children_and_layers_of_their_own_take_the_width_by_size() {
    let Some(r) = renderer() else { return };
    let mut host = line(json!({}), by(1.0), json!({}));
    host["render"] = json!({});
    host["init"]["size"] = json!([0, 0]);
    host["children"] = json!([{ "system": "s", "on": "static", "scale": 0.5 }]);
    for gpu in [false, true] {
        let all = json!({ "h": host, "s": line(taper(0.1), by(1.0), json!({})) });
        let Some((run, _)) = ran(r, all, json!({ "system": "h" }), 4, gpu) else { return };
        let found = sides(r, &run, 1);
        assert!(found.iter().all(|(w, p)| (w - p).abs() < 2e-3), "child gpu {gpu}: {found:?}");
        assert!(found.iter().any(|(w, _)| (w - 8.0).abs() < 0.6), "child gpu {gpu}: {found:?}");

        let fixed = json!({ "width": 16, "subdivide": 0, "smooth": false });
        let s = line(taper(0.1), fixed, json!({}));
        let own = json!({ "render": { "rope": by(1.0), "cutout": [0, 1, 0] } });
        let alone = ran(r, json!({ "s": s }), json!({}), 4, gpu).unwrap().1;
        let sized = ran(r, json!({ "s": s }), own.clone(), 4, gpu).unwrap().1;
        assert!(tall(&alone, 14) > 11 && tall(&sized, 14) < 5, "layer gpu {gpu}");
        let two = json!([{ "id": "a", "type": "particles", "system": "s", "opacity": 1 },
            { "id": "b", "type": "particles", "system": "s", "opacity": 0, "render": own["render"] }]);
        let mut run = Run::new(r, json!({ "s": s }), two, gpu).unwrap();
        let both = (0..4).map(|_| run.frame(r, 1.0 / 30.0)).last().unwrap();
        let off = both.iter().zip(&alone).filter(|(a, b)| a.abs_diff(**b) > 2).count();
        assert_eq!(off, 0, "a rope in pixels beside one by size, gpu {gpu}");
    }
}
