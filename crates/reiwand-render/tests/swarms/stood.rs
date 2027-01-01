use super::fields::system;
use super::*;
use reiwand_scene::PointerState;

fn of(color: &str, shape: Value, more: Value) -> Value {
    let init = json!({ "life": [1, 1], "size": [2, 2], "color": [color, color] });
    let mut s = system(shape.clone(), init, more);
    s["emitters"] = json!([{ "shape": shape, "rate": 30 }]);
    s
}

fn born(r: &Renderer, run: &Run, color: usize) -> Vec<[i32; 3]> {
    let all = r.particles(&run.view).unwrap().into_iter().flat_map(|(_, p)| p).flatten();
    let mut out: Vec<_> = all
        .filter(|p| p.age < p.life && p.color[color] > 0.5)
        .map(|p| [p.pos[0], p.pos[1], p.age * 100.0].map(|v| v.round() as i32))
        .collect();
    out.sort();
    out
}

fn families(point: Value, space: &str, warm: f32, link: Value) -> Value {
    let mut child = json!({ "system": "b", "on": "static" });
    link.as_object().into_iter().flatten().for_each(|(k, v)| child[k] = v.clone());
    let dot = json!({ "around": { "at": "p0", "count": 1, "radius": 0, "axis": [0, 0, 1] } });
    let more = json!({ "points": [point], "children": [child], "space": space, "prewarm": warm });
    let own = json!({ "space": space, "prewarm": warm });
    json!({ "a": of("#ff0000", dot, more), "b": of("#00ff00", json!({ "point": [0, 0] }), own) })
}

fn run(r: &Renderer, systems: Value, shift: [f32; 2], inside: bool, gpu: bool) -> Option<Run> {
    let at = [80.0 + shift[0], 40.0 + shift[1]];
    let layers = json!([{ "id": "p", "type": "particles", "system": "a", "transform": { "position": at } }]);
    let mut run = Run::new(r, systems, layers, gpu)?;
    for k in 0..40 {
        let at = [0.2 + k as f32 * 0.015, 0.25 + k as f32 * 0.01];
        run.runtime.set_pointer(PointerState {
            pos: Some(at),
            smooth: at,
            inside,
            ..PointerState::default()
        });
        run.frame(r, 1.0 / 30.0);
    }
    Some(run)
}

#[test]
fn a_static_child_is_born_where_its_parent_has_p0_step_by_step() {
    let Some(r) = renderer() else { return };
    let cursor = json!({ "follow": "cursor" });
    let fixed = json!({ "at": [30, 20], "space": "world" });
    let local = json!({ "at": [30, 20] });
    for gpu in [false, true] {
        for (name, point) in [("cursor", &cursor), ("world", &fixed), ("local", &local)] {
            for (space, warm, inside) in
                [("local", 0.0, true), ("world", 0.0, true), ("local", 0.5, true), ("world", 0.5, false)]
            {
                let all = families(point.clone(), space, warm, json!({}));
                let Some(run) = run(r, all, [12.0, -6.0], inside, gpu) else { return };
                let (parent, child) = (born(r, &run, 0), born(r, &run, 1));
                assert!(parent.len() > 20, "{name} {space} {warm} gpu {gpu}: {}", parent.len());
                assert_eq!(parent, child, "{name} {space} {warm} {inside} gpu {gpu}");
            }
        }
    }
}

#[test]
fn a_static_child_keeps_its_offset_turn_and_scale_at_a_p0_that_follows_the_cursor() {
    let Some(r) = renderer() else { return };
    let link = json!({ "offset": [10, 4], "angle": 90, "scale": 0.5 });
    for gpu in [false, true] {
        let mut all = families(json!({ "follow": "cursor" }), "local", 0.0, link.clone());
        all["b"]["emitters"][0]["shape"] = json!({ "point": [20, 0] });
        let Some(run) = run(r, all, [0.0, 0.0], true, gpu) else { return };
        let moved: Vec<_> = born(r, &run, 0).iter().map(|[x, y, t]| [x + 10, y + 14, *t]).collect();
        assert_eq!(moved, born(r, &run, 1), "gpu {gpu}");
    }
}
