use super::*;

fn flock(child: Json, layer: Json) -> Runtime {
    let root =
        still(json!({ "render": { "brightness": 2 }, "children": [{ "system": "b", "on": "follow" }] }));
    let middle =
        still(json!({ "render": { "brightness": 0 }, "children": [{ "system": "c", "on": "static" }] }));
    let last = still(json!({ "render": { "brightness": child } }));
    let mut own = json!({ "id": "p", "type": "particles", "system": "a" });
    layer.as_object().into_iter().flatten().for_each(|(k, v)| own[k] = v.clone());
    runtime(json!({ "a": root, "b": middle, "c": last }), json!([own]))
}

fn shines(rt: &mut Runtime) -> (Vec<f32>, f32) {
    let frame = rt.frame(VIEW, Quality::Q3);
    let Content::Particles { shine, .. } = &frame.draws[0].content else { panic!("no particles") };
    (frame.shine[shine.clone()].to_vec(), frame.draws[0].brightness)
}

#[test]
fn a_draw_carries_the_brightness_of_every_system_of_its_flock() {
    assert_eq!(shines(&mut flock(json!(3), json!({}))), (vec![2.0, 0.0, 3.0], 2.0));
    let layer = json!({ "brightness": 1.5, "instance": { "brightness": 2 } });
    assert_eq!(shines(&mut flock(json!(3), layer.clone())), (vec![6.0, 0.0, 9.0], 6.0));
    let mut own = layer;
    own["render"] = json!({ "brightness": 1 });
    assert_eq!(shines(&mut flock(json!(3), own)), (vec![3.0, 0.0, 9.0], 3.0), "only the root takes it");
}

#[test]
fn the_brightness_of_a_child_follows_its_value_every_frame() {
    let keys = json!({ "keys": [[0, 0], [1, 4]] });
    let mut rt = flock(keys, json!({}));
    let found = [0.25, 0.25, 0.25].map(|dt| {
        rt.advance(dt);
        shines(&mut rt).0[2]
    });
    assert_eq!(found, [1.0, 2.0, 3.0]);
}
