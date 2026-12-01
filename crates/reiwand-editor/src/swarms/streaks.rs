use super::parsed;
use anyhow::Result;
use serde_json::{Value, json};
use std::f64::consts::TAU;

const SAMPLES: usize = 96;
const SPAN: f64 = 2.0;

fn mean(range: &Value) -> f64 {
    let end = |i: usize| range[i].as_f64().unwrap_or(0.0);
    (end(0) + end(1)) / 2.0
}

fn mean_or(range: &Value, none: f64) -> f64 {
    if range.is_array() { mean(range) } else { range.as_f64().unwrap_or(none) }
}

fn drop(system: &Value, s: &Value, speed: f64, z: f64) -> Value {
    let focal = system["perspective"]["focal"].as_f64().unwrap_or(0.0);
    let plane = system["perspective"]["near"].as_f64().unwrap_or(1.0);
    let k = if focal > 0.0 && focal + z > plane { focal / (focal + z) } else { 1.0 };
    let num = |key: &str| s[key].as_f64().unwrap_or(0.0);
    let side = mean(&system["init"]["size"]) * k;
    let spanned = s["depth"] == "segment";
    let speed = if spanned { speed.hypot(mean(&system["init"]["depth_speed"])) } else { speed };
    let near = if s["depth"] == "projected" || spanned { k } else { 1.0 };
    let reach = (num("time") * speed * near).clamp(num("min") * near, num("max").max(num("min")) * near);
    let long = if s["mode"] == "relative" {
        side * (num("time") * speed).clamp(num("min"), num("max").max(num("min")))
    } else {
        side + reach
    };
    json!({ "z": z, "k": k, "side": side, "long": long })
}

pub(super) fn stretch(system: &Value, render: &Value) -> Value {
    let Some(s) = render.get("stretch").filter(|s| s.is_object()) else { return Value::Null };
    let (speed, side) = (mean(&system["init"]["speed"]), mean(&system["init"]["size"]));
    let num = |k: &str| s[k].as_f64().unwrap_or(0.0);
    let reach = (num("time") * speed).clamp(num("min"), num("max").max(num("min")));
    let long = if s["mode"] == "relative" { side * reach } else { side + reach };
    let depth = &system["init"]["depth"];
    let (z0, z1) = (depth[0].as_f64().unwrap_or(0.0), depth[1].as_f64().unwrap_or(0.0));
    let drops: Vec<Value> = if system["perspective"].is_object() {
        [z0.min(z1), z0.max(z1)].map(|z| drop(system, s, speed, z)).into()
    } else {
        Vec::new()
    };
    json!({ "mode": s["mode"], "depth": s["depth"], "time": num("time"), "min": num("min"), "max": num("max"),
        "anchor": s["anchor"].clone(),
        "speed": speed, "side": side, "long": long,
        "across": side * super::proportion::cover(render),
        "drops": drops })
}

fn wave(what: &str, from: &str, scale: [f64; 2], u: f64, turn: f64) -> f64 {
    let w = (turn.sin() + 1.0) / 2.0;
    match (what, from) {
        ("position", _) => w,
        ("size", "top") => 1.0 + (scale[0] + u * (scale[1] - scale[0])) * turn.sin(),
        (_, "top") => 1.0 - (scale[0] + u * (scale[1] - scale[0])) * w,
        _ => scale[0] + u * (scale[1] - scale[0]) * w,
    }
}

pub(super) fn waves(system: &Value) -> Vec<Value> {
    let list = system["forces"].as_array().into_iter().flatten().enumerate();
    list.filter_map(|(index, f)| {
        let o = f.get("oscillate")?;
        let (what, from) = (o["what"].as_str()?, o["from"].as_str().unwrap_or(""));
        let scale = [o["scale"][0].as_f64()?, o["scale"][1].as_f64()?];
        let (freq, phase) = (mean_or(&o["freq"], 1.0), mean_or(&o["phase"], 0.0));
        let turn = |i: usize| TAU * (freq * SPAN * i as f64 / SAMPLES as f64 + phase);
        let curve =
            |u: f64| -> Vec<f64> { (0..=SAMPLES).map(|i| wave(what, from, scale, u, turn(i))).collect() };
        Some(json!({ "index": index, "what": what, "from": from, "scale": scale, "seconds": SPAN,
            "shared": o["random"] == "shared", "curves": [curve(0.0), curve(0.5), curve(1.0)] }))
    })
    .collect()
}

pub(super) fn checked(stretch: Option<&Value>) -> Result<()> {
    stretch
        .filter(|s| s.as_str() != Some("none"))
        .map_or(Ok(()), |s| parsed::<reiwand_scene::Stretch>(s, "stretch"))
}

pub(super) fn words(order: Option<&str>, blend: Option<&str>) -> Result<()> {
    if let Some(o) = order.filter(|o| *o != "none") {
        parsed::<reiwand_scene::Stack>(&json!(o), "order")?;
    }
    blend.map_or(Ok(()), |b| parsed::<reiwand_scene::SystemBlend>(&json!(b), "blend"))
}
