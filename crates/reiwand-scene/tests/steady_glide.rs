use reiwand_scene::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;

fn runtime(follow: &str) -> Runtime {
    let glide = json!({ "amount": 1, "delay": 0.3, "pointer": 1, "offset": [0, 0], "gyro": false, "follow": follow, "rate": 6.667 });
    let text =
        json!({ "schema": SCHEMA, "canvas": { "size": [1000, 500], "parallax": glide }, "layers": [] });
    let scene = Scene::load(&reiwand_fill::whole(&text.to_string()), &BTreeMap::new()).unwrap();
    Runtime::new(Arc::new(scene), Values::new())
}

fn crossing(rt: &mut Runtime, fps: f64) -> f32 {
    let (dt, mut p, mut worst) = (1.0 / fps, [0.5_f32; 2], 0.0_f32);
    for frame in 0..60 {
        let x = 0.1 + 0.8 * frame as f32 / 59.0;
        rt.advance(dt);
        rt.set_pointer(PointerState {
            pos: Some([x; 2]),
            smooth: [x; 2],
            inside: true,
            ..Default::default()
        });
        p = p.map(|v| v + (x - v) * (6.667 * dt as f32).min(1.0));
        let got = rt.parallax();
        worst = worst.max((0..2).map(|i| (got[i] - (p[i] - 0.5)).abs()).fold(0.0, f32::max));
    }
    worst
}

#[test]
fn a_steady_parallax_moves_a_share_of_the_way_to_the_pointer_each_frame() {
    assert_eq!(crossing(&mut runtime("steady"), 30.0), 0.0);
    assert_eq!(crossing(&mut runtime("steady"), 4.0), 0.0, "long frames take the whole interval");
    assert!(crossing(&mut runtime("spring"), 30.0) > 1e-3, "the spring stays as it was");
}

#[test]
fn a_steady_parallax_starts_at_rest_in_the_middle() {
    let mut rt = runtime("steady");
    for _ in 0..10 {
        rt.advance(1.0 / 60.0);
        rt.set_pointer(PointerState::default());
        assert_eq!(rt.parallax(), [0.0, 0.0]);
    }
}
