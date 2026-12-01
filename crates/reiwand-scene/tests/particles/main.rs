use reiwand_scene::*;
use serde_json::{Value as Json, json};
use std::collections::BTreeMap;
use std::sync::Arc;

#[path = "../prefill/mod.rs"]
mod prefill;

mod aspects;
mod axis;
mod blends;
mod capped;
mod drifts;
mod extremes;
mod fallen;
mod fields;
mod filled;
mod listened;
mod longseek;
mod noised;
mod phases;
mod pushed;
mod scheduled;
mod steering;
mod strands;
mod strokes;
mod swayed;
mod validated;
mod volume;
mod walls;

const VIEW: [f32; 4] = [0.0, 0.0, 200.0, 100.0];

fn props() -> BTreeMap<String, Property> {
    reiwand_scene::prefill::properties(serde_json::from_str(include_str!("../props.json")).unwrap())
}

fn sparks() -> Json {
    json!({
        "capacity": 500, "seed": 3,
        "emitters": [{ "shape": { "box": { "from": [0, 80], "to": [200, 100] } }, "rate": 200 }],
        "init": { "life": [0.5, 1.5], "speed": [20, 60], "angle": [250, 290], "size": [2, 4] },
        "forces": [{ "gravity": { "plane": [0, 30], "depth": 0 } }, { "turbulence": { "strength": 20, "scale": 0.05 } }, { "drag": 0.2 }],
        "collide": [{ "bounds": "canvas", "bounce": 0.5 }]
    })
}

fn with(mut base: Json, patch: Json) -> Json {
    patch.as_object().unwrap().iter().for_each(|(k, v)| base[k] = v.clone());
    base
}

fn scene(system: Json, visible: bool) -> String {
    let layer = json!({ "blend_space": "canvas", "id": "p", "type": "particles", "system": "dots", "visible": visible });
    let assets = json!({ "dot": { "path": "dot.png", "linear": true, "atlas": [2, 2] } });
    let doc = json!({ "schema": SCHEMA, "canvas": { "size": [200, 100] }, "layers": [layer], "particles": { "dots": prefill::completed(system) }, "assets": assets });
    reiwand_fill::whole(&doc.to_string())
}

fn runtime(text: &str) -> Runtime {
    let props = props();
    Runtime::new(Arc::new(Scene::load(&reiwand_fill::whole(text), &props).unwrap()), effective(&props, &[]))
}

fn run(text: &str, frames: usize, quality: Quality) -> Cloud {
    let mut rt = runtime(text);
    let bake = Bake::new(&rt.scene, 0, Tier::T3, false, |_| None).unwrap();
    let (mut cloud, mut stamp) = (Cloud::new(bake.allocs[0]), 0);
    for _ in 0..frames {
        rt.advance(1.0 / 30.0);
        rt.frame(VIEW, quality);
        let swarm = rt.swarm(0).unwrap();
        if std::mem::replace(&mut stamp, swarm.stamp) != swarm.stamp {
            swarm.steps.iter().for_each(|s| cloud.step(&bake.apply(0, s), &bake.points));
        }
    }
    cloud
}

fn issues(system: Json) -> Vec<Issue> {
    Scene::from_json(&reiwand_fill::whole(&scene(system, true))).unwrap().validate(&props())
}

fn done(mut doc: Json) -> String {
    doc["particles"] = prefill::all(doc["particles"].take());
    reiwand_fill::whole(&doc.to_string())
}
