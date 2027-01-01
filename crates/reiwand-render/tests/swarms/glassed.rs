use super::drawn::seen_all;
use super::glows::{SHOW, close, disc, kid, strand};
use super::*;

const TIMES: &str = "fn particle(p: Sprite) -> Sprite {\n    return p;\n}\nfn pixel(p: Pixel) -> vec4<f32> {\n    return vec4<f32>(p.sample.rgb * p.color.rgb * p.brightness, p.sample.a * p.color.a);\n}\n";

fn shining(r: &Renderer, looks: [(f32, &str); 2], more: Value, gpu: bool) -> Option<[u8; 2]> {
    let light = json!({ "normal": "pair", "units": "size", "amount": 0, "color": "light" });
    let [mut root, mut kid] = [([40.0, 40.0], kid("follow"), looks[0]), ([0.0; 2], json!({}), looks[1])]
        .map(|(at, more, (b, _))| disc(at, json!(b), more));
    for (s, (_, shader)) in [&mut root, &mut kid].into_iter().zip(looks) {
        s["render"]["refract"] = light.clone();
        if !shader.is_empty() {
            s["render"]["shader"] = json!(shader);
        }
        more.as_object().into_iter().flatten().for_each(|(k, v)| s["init"][k] = v.clone());
    }
    let card = r#"{ "id": "ID", "stage": "particle", "cost": {} }"#;
    let cards = ["times", "show"].map(|id| card.replace("ID", id));
    let files = [
        ("effects/times.json", cards[0].as_str()),
        ("effects/times.wgsl", TIMES),
        ("effects/show.json", cards[1].as_str()),
        ("effects/show.wgsl", SHOW),
    ];
    let back = json!({ "id": "b", "type": "solid", "color": "#606060", "size": [160, 80],
        "transform": { "position": [80, 40] } });
    let layer = json!({ "id": "p", "type": "particles", "system": "s" });
    let systems = json!({ "s": root, "kid": kid });
    let (p, left) = seen_all(r, (systems, vec![back, layer]), (&files, "srgb"), gpu)?;
    assert!(left.is_empty(), "{left:?}");
    Some([at(&p, 40, 40)[0], at(&p, 85, 40)[0]])
}

#[test]
fn light_that_refracts_counts_the_brightness_of_a_pixel_function_once() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        for b in [0.5, 1.0, 2.0, 3.0] {
            let Some(plain) = shining(r, [(b, ""), (b, "")], json!({}), gpu) else { return };
            let found = shining(r, [(b, "times"), (b, "times")], json!({}), gpu).unwrap();
            close(found[0], plain[0], &format!("gpu {gpu}, brightness {b}"));
        }
        let white = json!({ "color": ["#ffffff", "#ffffff"] });
        let plain = shining(r, [(2.5, ""), (2.5, "")], white.clone(), gpu).unwrap();
        let found = shining(r, [(2.5, "times"), (2.5, "times")], white, gpu).unwrap();
        close(found[0], plain[0], &format!("gpu {gpu}, a white sprite beyond one"));
    }
}

#[test]
fn a_pixel_function_without_the_color_keeps_its_light_beside_brighter_systems() {
    let Some(r) = renderer() else { return };
    for gpu in [false, true] {
        let Some(alone) = shining(r, [(1.0, "show"), (1.0, "show")], json!({}), gpu) else { return };
        let plain = shining(r, [(3.0, ""), (3.0, "")], json!({}), gpu).unwrap();
        let found = shining(r, [(3.0, ""), (1.0, "show")], json!({}), gpu).unwrap();
        close(found[0], plain[0], &format!("gpu {gpu}: the plain one"));
        close(found[1], alone[1], &format!("gpu {gpu}: the one with the function"));
    }
}

#[test]
fn a_rope_of_a_system_with_a_pixel_function_takes_its_brightness_once() {
    let Some(r) = renderer() else { return };
    let files = [
        ("effects/times.json", r#"{ "id": "times", "stage": "particle", "cost": {} }"#),
        ("effects/times.wgsl", TIMES),
    ];
    let shown = |shader: Value, gpu: bool| {
        let light = json!({ "normal": "pair", "units": "size", "amount": 0, "color": "light" });
        let look = json!({ "rope": { "width": 12, "subdivide": 2 }, "refract": light, "shader": shader });
        let mut s = strand(look, 2.0);
        s["init"]["size"] = json!([0, 0]);
        s["prewarm"] = json!(2);
        let back = json!({ "id": "b", "type": "solid", "color": "#606060", "size": [160, 80],
            "transform": { "position": [80, 40] } });
        let layer = json!({ "id": "p", "type": "particles", "system": "s" });
        seen_all(r, (json!({ "s": s }), vec![back, layer]), (&files, "srgb"), gpu)
            .map(|(p, _)| at(&p, 60, 40)[0])
    };
    for gpu in [false, true] {
        let Some(plain) = shown(Value::Null, gpu) else { return };
        assert!(plain > 110, "gpu {gpu}: the rope shines: {plain}");
        close(shown(json!("times"), gpu).unwrap(), plain, &format!("gpu {gpu}"));
    }
}
