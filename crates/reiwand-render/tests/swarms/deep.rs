use super::fields::{agree, both, system};
use super::*;

fn layers() -> Value {
    json!([{ "blend_space": "canvas", "id": "p", "type": "particles", "system": "s" }])
}

fn kid(more: Value) -> Value {
    let ring = json!({ "circle": { "center": [0, 0], "radius": 3 } });
    let mut s = system(ring, json!({ "life": [3, 3], "speed": [5, 10], "angle": [0, 360] }), more);
    (s["capacity"], s["emitters"][0]["rate"], s["emitters"][0]["bursts"]) =
        (json!(512), json!(20), json!([{ "count": 2 }]));
    s
}

#[test]
fn children_of_parents_in_depth_agree_on_both_paths() {
    let Some(r) = renderer() else { return };
    let init = json!({ "life": [0.2, 0.5], "speed": [10, 30], "angle": [0, 360], "depth": [0, 300], "depth_speed": [-40, 40] });
    let children = json!([{ "system": "flat", "on": "death", "inherit": ["size", "velocity"] },
        { "system": "deep", "on": "follow", "inherit": ["velocity"], "follow_inherit": true },
        { "system": "near", "on": "spawn", "inherit": ["velocity"] }]);
    let parent = system(
        json!({ "box": { "from": [40, 20], "to": [120, 60] } }),
        init,
        json!({ "capacity": 64, "perspective": { "focal": 200, "near": 1, "drag": "plane" }, "children": children }),
    );
    let deep = json!({ "perspective": { "focal": 200, "near": 1, "drag": "plane" } });
    let mut near = kid(deep.clone());
    near["init"]["depth"] = json!([5, 10]);
    let systems = json!({ "s": parent, "flat": kid(json!({})), "deep": kid(deep), "near": near });
    let Some(found) = both(r, &systems, &layers(), 24) else { return };
    agree("children in depth", &found, 0.05);
    let [cpu, _] = &found;
    assert!(cpu.iter().any(|p| p.depth[0] > 5.0), "deep children took the depth of their parents");
    assert!(
        cpu.iter().any(|p| p.depth[1].abs() > 1.0),
        "deep children took the speed in depth of their parents"
    );
}

#[test]
fn boids_born_at_one_point_agree_on_both_paths_and_spread() {
    let Some(r) = renderer() else { return };
    let flock = json!({ "boids": { "radius": 20, "separation": 3, "alignment": 1, "cohesion": 0.2, "max_speed": 60 } });
    let mut s = system(json!({ "point": [80, 40] }), json!({}), json!({ "forces": [flock] }));
    s["emitters"][0] = json!({ "shape": { "point": [80, 40] }, "bursts": [{ "count": 24 }] });
    let Some(first) = both(r, &json!({ "s": s.clone() }), &layers(), 1) else { return };
    agree("stacked boids", &first, 0.05);
    let Some(later) = both(r, &json!({ "s": s }), &layers(), 8) else { return };
    for (path, all) in ["cpu", "gpu"].iter().zip(&later) {
        let apart = all.iter().enumerate().flat_map(|(i, p)| {
            all[i + 1..].iter().map(move |q| (p.pos[0] - q.pos[0]).hypot(p.pos[1] - q.pos[1]))
        });
        let spread =
            all.iter().map(|p| (p.pos[0] - 80.0).hypot(p.pos[1] - 40.0)).sum::<f32>() / all.len() as f32;
        assert!(
            apart.fold(f32::MAX, f32::min) > 1e-3 && spread > 0.2,
            "{path}: the flock stayed stacked, {spread}"
        );
    }
}

#[test]
fn a_follow_child_advanced_at_birth_agrees_on_both_paths() {
    let Some(r) = renderer() else { return };
    let point = json!({ "point": [20, 40] });
    let mut parent =
        system(point.clone(), json!({ "life": [20, 20], "angle": [0, 0] }), json!({ "capacity": 8 }));
    parent["emitters"][0] = json!({ "shape": point, "bursts": [{ "count": 2 }] });
    parent["children"] = json!([{ "system": "kid", "on": "follow", "prewarm_each": 2.6 }]);
    let mut kid = system(
        json!({ "point": [0, 0] }),
        json!({ "life": [20, 20], "speed": [10, 10], "angle": [0, 0] }),
        json!({ "capacity": 64 }),
    );
    kid["emitters"][0]["rate"] = json!(1.5);
    let systems = json!({ "s": parent, "kid": kid });
    let Some(found) = both(r, &systems, &layers(), 3) else { return };
    agree("children advanced at birth", &found, 0.05);
    let [cpu, _] = &found;
    assert!(cpu.iter().any(|p| p.age > 1.0), "the advanced children are born already old");
}

#[test]
fn drag_of_the_depth_speed_agrees_on_both_paths() {
    let Some(r) = renderer() else { return };
    let init = json!({ "life": [3, 3], "speed": [10, 30], "angle": [0, 360], "depth": [0, 100], "depth_speed": [200, 300] });
    let more = json!({ "capacity": 64, "perspective": { "focal": 200, "near": 1, "drag": "all" }, "forces": [{ "drag": 2 }] });
    let systems = json!({ "s": system(json!({ "box": { "from": [40, 20], "to": [120, 60] } }), init, more) });
    let Some(found) = both(r, &systems, &layers(), 24) else { return };
    agree("drag in depth", &found, 0.05);
    let [cpu, _] = &found;
    assert!(cpu.iter().all(|p| p.depth[1] < 300.0 * (-1.5 * p.age).exp()), "the speed in depth slowed down");
}

#[test]
fn a_linear_drag_agrees_on_both_paths() {
    let Some(r) = renderer() else { return };
    let init = json!({ "life": [3, 3], "speed": [40, 90], "angle": [0, 360], "depth": [0, 100], "depth_speed": [200, 300] });
    let more = json!({ "capacity": 64, "drag_law": "linear", "perspective": { "focal": 200, "near": 1, "drag": "all" },
        "forces": [{ "drag": 2 }, { "gravity": { "plane": [0, 50], "depth": 0 } }] });
    let systems = json!({ "s": system(json!({ "box": { "from": [40, 20], "to": [120, 60] } }), init, more) });
    let Some(found) = both(r, &systems, &layers(), 24) else { return };
    agree("linear drag", &found, 0.05);
}

#[test]
fn gravity_in_depth_agrees_on_both_paths() {
    let Some(r) = renderer() else { return };
    let init = json!({ "life": [3, 3], "speed": [40, 90], "angle": [0, 360], "depth": [0, 100], "depth_speed": [0, 0] });
    for law in ["exponential", "linear"] {
        let more = json!({ "capacity": 64, "drag_law": law, "perspective": { "focal": 200, "near": 1, "drag": "all" },
            "forces": [{ "drag": 0.5 }, { "gravity": { "plane": [0, 50], "depth": 200 } }] });
        let systems = json!({ "s": system(json!({ "box": { "from": [40, 20], "to": [120, 60] } }), init.clone(), more) });
        let Some(found) = both(r, &systems, &layers(), 24) else { return };
        agree(&format!("gravity in depth, {law} drag"), &found, 0.05);
        assert!(found[1].iter().all(|p| p.depth[1] > 10.0), "the gravity in depth pushes away on the GPU");
    }
}
