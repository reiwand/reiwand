use super::drawn::{dot, seen_all};
use super::*;
use image::{Rgba, RgbaImage};

pub(super) const SHOW: &str = "fn particle(p: Sprite) -> Sprite {\n    return p;\n}\nfn pixel(p: Pixel) -> vec4<f32> {\n    return vec4<f32>(vec3<f32>(p.brightness / 4.0), 1.0);\n}\n";

const FILES: [(&str, &str); 2] = [
    ("effects/show.json", r#"{ "id": "show", "stage": "particle", "cost": {} }"#),
    ("effects/show.wgsl", SHOW),
];

pub(super) fn disc(at: [f32; 2], brightness: Value, more: Value) -> Value {
    let init =
        json!({ "life": [30, 30], "speed": [0, 0], "size": [30, 30], "color": ["#402010", "#402010"] });
    let mut s = dot(at, json!({ "init": init, "render": { "brightness": brightness } }));
    more["render"].as_object().into_iter().flatten().for_each(|(k, v)| s["render"][k] = v.clone());
    let rest = more.as_object().into_iter().flatten().filter(|(k, _)| *k != "render");
    rest.for_each(|(k, v)| s[k] = v.clone());
    s
}

pub(super) fn kid(on: &str) -> Value {
    json!({ "children": [{ "system": "kid", "on": on, "offset": [45, 0] }] })
}

fn drawn(r: &Renderer, systems: Value, layer: Value, gpu: bool) -> Option<Vec<u8>> {
    let mut own = json!({ "id": "p", "type": "particles", "system": "s" });
    layer.as_object().into_iter().flatten().for_each(|(k, v)| own[k] = v.clone());
    let (pixels, left) = seen_all(r, (systems, vec![own]), (&FILES, "srgb"), gpu)?;
    assert!(left.is_empty(), "{left:?}");
    Some(pixels)
}

pub(super) fn close(got: u8, wanted: u8, what: &str) {
    assert!(got.abs_diff(wanted) <= 1, "{what}: {got}, not {wanted}");
}

#[test]
fn every_system_of_a_flock_shines_with_its_own_brightness() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        for on in ["static", "follow", "spawn"] {
            let from = if on == "static" { 40.0 } else { 0.0 };
            for (parent, child) in [(1.0, 1.0), (3.0, 1.0), (1.0, 3.0), (0.0, 1.0)] {
                let systems = json!({ "s": disc([40.0, 40.0], json!(parent), kid(on)),
                    "kid": disc([from, from], json!(child), json!({})) });
                let Some(p) = drawn(r, systems, json!({}), gpu) else { return };
                let what = format!("gpu {gpu} {on} {parent} over {child}");
                close(at(&p, 40, 40)[0], (64.0 * parent) as u8, &format!("{what}, the parent"));
                close(at(&p, 85, 40)[0], (64.0 * child) as u8, &format!("{what}, the child"));
            }
        }
    }
}

#[test]
fn the_child_of_a_dead_parent_and_the_child_of_a_child_keep_their_brightness() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let mut dies = disc([30.0, 40.0], json!(3), kid("death"));
        dies["init"]["life"] = json!([0.02, 0.02]);
        let middle = json!({ "children": [{ "system": "last", "on": "follow", "offset": [45, 0] }] });
        let systems = json!({ "s": dies, "kid": disc([0.0, 0.0], json!(0), middle),
            "last": disc([0.0, 0.0], json!(2), json!({})) });
        let Some(p) = drawn(r, systems, json!({}), gpu) else { return };
        let found = [75, 120].map(|x| at(&p, x, 40)[0]);
        assert_eq!(found[0], 0, "gpu {gpu}: the one at 0 is black");
        close(found[1], 128, &format!("gpu {gpu}: the child of the one at 0"));
    }
}

#[test]
fn the_layer_and_its_instance_brighten_the_whole_flock_and_its_render_only_the_root() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let systems = json!({ "s": disc([40.0, 40.0], json!(3), kid("follow")),
            "kid": disc([0.0, 0.0], json!(0.5), json!({})) });
        let both = json!({ "brightness": 1.5, "instance": { "brightness": 2 } });
        let Some(p) = drawn(r, systems.clone(), both.clone(), gpu) else { return };
        close(at(&p, 85, 40)[0], 96, &format!("gpu {gpu}: the child, three times"));
        let mut own = both;
        own["render"] = json!({ "brightness": 1 });
        let p = drawn(r, systems, own, gpu).unwrap();
        close(at(&p, 40, 40)[0], 192, &format!("gpu {gpu}: the root with the render of the layer"));
        close(at(&p, 85, 40)[0], 96, &format!("gpu {gpu}: the child with its own"));
    }
}

#[test]
fn a_pixel_function_reads_the_brightness_of_its_own_system() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        for (parent, child) in [(3.0, 1.0), (1.0, 3.0), (0.0, 2.0)] {
            let systems = json!({ "s": disc([40.0, 40.0], json!(parent), kid("follow")),
                "kid": disc([0.0, 0.0], json!(child), json!({ "render": { "shader": "show" } })) });
            let Some(p) = drawn(r, systems, json!({}), gpu) else { return };
            let what = format!("gpu {gpu} {parent} over {child}");
            close(at(&p, 85, 40)[0], (child * 255.0 / 4.0 + 0.5) as u8, &what);
        }
    }
}

pub(super) fn strand(render: Value, brightness: f32) -> Value {
    let init = json!({ "life": [4, 4], "speed": [40, 40], "angle": [0, 0], "size": [12, 12], "color": ["#402010", "#402010"] });
    let more = json!({ "init": init, "capacity": 100, "render": render,
        "emitters": [{ "shape": { "point": [20, 40] }, "rate": 30, "max_per_step": 1 }] });
    disc([20.0, 40.0], json!(brightness), more)
}

fn strung(r: &Renderer, render: Value, pair: [f32; 2], gpu: bool) -> Option<Vec<u8>> {
    let parent = json!({ "children": [{ "system": "kid", "on": "static" }] });
    let systems = json!({ "s": disc([140.0, 15.0], json!(pair[0]), parent), "kid": strand(render, pair[1]) });
    let back = RgbaImage::from_pixel(160, 80, Rgba([60, 60, 60, 255]));
    let bump = RgbaImage::from_pixel(8, 8, Rgba([128, 128, 255, 255]));
    let layers = json!([{ "id": "back", "type": "image", "image": "back", "size": [160, 80],
        "transform": { "position": [80, 40] } }, { "id": "p", "type": "particles", "system": "s", "blend": "add" }]);
    let assets = json!({ "back": { "path": "back.png" }, "bump": { "path": "bump.png", "linear": true } });
    let images = vec![("back", Pixels::new(back)), ("bump", Pixels::new(bump))];
    let mut run = Run::with(r, (systems, layers, assets), images, gpu)?;
    run.view.set_particle_trails(r, reiwand_scene::Tier::T3);
    Some((0..40).map(|_| run.frame(r, 1.0 / 30.0)).last().unwrap())
}

#[test]
fn ropes_trails_and_light_that_refracts_shine_with_their_own_system() {
    let Some(r) = renderer() else { return };
    let trail = json!({ "trail": { "length": 12, "width": 1 } });
    let light = json!({ "rope": { "width": 12, "subdivide": 2 },
        "refract": { "normal": "bump", "units": "size", "amount": 0.3, "color": "light" } });
    let looks =
        [("rope", json!({ "rope": { "width": 12, "subdivide": 2 } })), ("trail", trail), ("light", light)];
    for gpu in [false, true] {
        for (name, look) in &looks {
            let shown = |pair| strung(r, look.clone(), pair, gpu).map(|p| at(&p, 60, 40)[0]);
            let Some(one) = shown([1.0, 1.0]) else { return };
            let three = shown([3.0, 3.0]).unwrap();
            assert!(one > 60 && three > one + 15, "gpu {gpu} {name}: {one} {three}");
            let found = [shown([3.0, 1.0]), shown([0.0, 3.0])];
            assert_eq!(found, [Some(one), Some(three)], "gpu {gpu} {name}");
        }
    }
}

#[test]
fn two_systems_that_refract_as_light_keep_a_brightness_each() {
    let Some(r) = renderer() else { return };
    let light = json!({ "refract": { "normal": "bump", "units": "size", "amount": 0.3, "color": "light" } });
    let pair = |parent: f32, child: f32, gpu: bool| {
        let mut root = disc([40.0, 40.0], json!(parent), kid("follow"));
        let mut kid = disc([0.0, 0.0], json!(child), json!({ "render": light }));
        root["render"]["refract"] = light["refract"].clone();
        [&mut root, &mut kid].into_iter().for_each(|s| s["init"]["color"] = json!(["#ffffff", "#ffffff"]));
        let systems = json!({ "s": root, "kid": kid });
        let back = RgbaImage::from_pixel(160, 80, Rgba([120, 120, 120, 255]));
        let bump = RgbaImage::from_pixel(8, 8, Rgba([128, 128, 255, 255]));
        let layers = json!([{ "id": "back", "type": "image", "image": "back", "size": [160, 80],
            "transform": { "position": [80, 40] } }, { "id": "p", "type": "particles", "system": "s" }]);
        let assets =
            json!({ "back": { "path": "back.png" }, "bump": { "path": "bump.png", "linear": true } });
        let images = vec![("back", Pixels::new(back)), ("bump", Pixels::new(bump))];
        let mut run = Run::with(r, (systems, layers, assets), images, gpu)?;
        let p = (0..6).map(|_| run.frame(r, 1.0 / 30.0)).last().unwrap();
        Some([at(&p, 40, 40)[0], at(&p, 85, 40)[0]])
    };
    for gpu in [false, true] {
        let Some([one, _]) = pair(1.0, 1.0, gpu) else { return };
        let [four, other] = pair(4.0, 4.0, gpu).unwrap();
        assert!(four == other && four > one + 40, "gpu {gpu}: {one} {four} {other}");
        for (found, wanted) in [
            (pair(4.0, 1.0, gpu), [four, one]),
            (pair(1.0, 4.0, gpu), [one, four]),
            (pair(0.0, 4.0, gpu), [120, four]),
        ] {
            let found = found.unwrap();
            assert!((0..2).all(|i| found[i].abs_diff(wanted[i]) <= 2), "gpu {gpu}: {found:?} {wanted:?}");
        }
    }
}

#[test]
fn a_still_flock_inside_a_kept_group_follows_the_brightness_of_its_child() {
    let Some(r) = renderer() else { return };
    let keys = json!({ "keys": [[0, 0], [1, 4]] });
    let systems = json!({ "s": disc([40.0, 40.0], json!(1), kid("static")),
        "kid": disc([40.0, 40.0], keys, json!({})) });
    let still = json!({ "id": "p", "type": "particles", "system": "s", "instance": { "time_scale": 0 } });
    for cache in [false, true] {
        let layers = json!([{ "id": "g", "type": "group", "cache": cache, "layers": [still.clone()] }]);
        let Some(mut run) = Run::new(r, systems.clone(), layers, false) else { return };
        let found = (0..8).map(|_| at(&run.frame(r, 0.125), 85, 40)[0]).collect::<Vec<_>>();
        assert!(found.windows(2).skip(1).all(|w| w[1] > w[0]), "cache {cache}: {found:?}");
    }
}
