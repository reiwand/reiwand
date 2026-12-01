use super::drawn::dot;
use super::*;

fn flock(kid: Value, layer: Value) -> (Value, Value) {
    let smoke = dot(
        [80.0, 40.0],
        json!({ "children": [{ "system": "kid", "on": "follow", "probability": 1.0 }],
            "init": { "life": [100, 100], "speed": [0, 0], "size": [2, 2], "color": ["#808080", "#808080"] } }),
    );
    let kid = dot(
        [0.0, 0.0],
        json!({ "render": kid, "capacity": 1, "emitters": [{ "shape": { "point": [0, 0] }, "rate": 1000 }], "init": { "life": [100, 100], "speed": [0, 0], "size": [20, 20], "color": ["#004000", "#004000"] } }),
    );
    let mut layer = layer;
    layer["id"] = json!("p");
    layer["type"] = json!("particles");
    layer["system"] = json!("smoke");
    layer["blend_space"] = json!("canvas");
    let floor = dot(
        [80.0, 40.0],
        json!({ "init": { "life": [100, 100], "speed": [0, 0], "size": [100, 100], "color": ["#808080", "#808080"] } }),
    );
    let floor_layer =
        json!({ "blend_space": "canvas", "id": "floor", "type": "particles", "system": "floor" });
    (json!({ "smoke": smoke, "kid": kid, "floor": floor }), json!([floor_layer, layer]))
}

fn render(blend: Value) -> Value {
    let mut r = json!({ "aspect": 1.0, "fps": 12.0, "mix": false, "size_over_life": [], "color_over_life": [],
        "cycles": null, "angle": null, "lit": false });
    r["blend"] = if blend.is_null() { json!("layer") } else { blend };
    r
}

fn kid_pixel(r: &Renderer, systems: (Value, Value), gpu: bool) -> Option<[u8; 3]> {
    let mut run = Run::new(r, systems.0, systems.1, gpu)?;
    run.frame(r, 0.0);
    let pixels = (0..4).map(|_| run.frame(r, 1.0 / 30.0)).last().unwrap();
    let parent = at(&pixels, 60, 40);
    assert!(near(parent, [128, 128, 128]), "gpu {gpu}: the floor is drawn: {parent:?}");
    Some(at(&pixels, 80, 40))
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 14)
}

#[test]
fn a_child_system_without_a_blend_of_its_own_is_drawn_with_the_layer_blend() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let Some(got) = kid_pixel(r, flock(render(Value::Null), json!({})), gpu) else { continue };
        assert!(near(got, [0, 64, 0]), "gpu {gpu}: {got:?}");
    }
}

#[test]
fn a_child_system_may_be_added_to_the_picture_while_its_parent_is_laid_over_it() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let Some(got) = kid_pixel(r, flock(render(json!("add")), json!({})), gpu) else { continue };
        assert!(near(got, [128, 141, 128]), "gpu {gpu}: the child adds its colour to the grey: {got:?}");
    }
}

#[test]
fn a_child_system_may_be_laid_over_the_picture_while_the_layer_adds() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let layer = json!({ "blend": "add" });
        let Some(got) = kid_pixel(r, flock(render(json!("normal")), layer), gpu) else { continue };
        assert!(
            near(got, [0, 64, 0]),
            "gpu {gpu}: an explicit normal is not the blend of the layer: {got:?}"
        );
    }
}

#[test]
fn a_system_blend_acts_inside_a_layer_that_is_drawn_apart() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let layer = json!({ "blend": "overlay" });
        let (Some(plain), Some(added)) = (
            kid_pixel(r, flock(render(Value::Null), layer.clone()), gpu),
            kid_pixel(r, flock(render(json!("add")), layer), gpu),
        ) else {
            continue;
        };
        assert!(plain != added, "gpu {gpu}: the child adds inside the isolated layer: {plain:?} {added:?}");
    }
}
