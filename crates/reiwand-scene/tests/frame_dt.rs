use reiwand_scene::{Runtime, SCHEMA, Scene};
use serde_json::json;
use std::sync::Arc;

fn runtime() -> Runtime {
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [100, 100] }, "layers": [] });
    let scene = Scene::from_json(&reiwand_fill::whole(&text.to_string())).unwrap();
    Runtime::new(Arc::new(scene), Default::default())
}

#[test]
fn dt_is_the_whole_interval_of_the_frame() {
    let mut rt = runtime();
    let mut seen = Vec::new();
    for frame in 1..=20 {
        rt.advance(f64::from(frame) / 10.0 - rt.time());
        seen.push(rt.dt());
    }
    assert!(seen.iter().all(|dt| (dt - 0.1).abs() < 1e-4), "{seen:?}");
    rt.advance(0.15);
    assert!((rt.dt() - 0.15).abs() < 1e-4, "{}", rt.dt());
}
