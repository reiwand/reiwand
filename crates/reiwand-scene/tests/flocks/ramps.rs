use super::{Fly, still};
use serde_json::json;

fn faded(seconds: f64) -> f32 {
    let wave = json!({ "what": "size", "from": "floor", "freq": [1, 1], "scale": [0, 0], "phase": [0, 0], "mask": [1, 1] });
    let force = json!({ "oscillate": wave, "window": [0, 0.4, 1, 1] });
    let mut fly = Fly::of(json!({ "a": still(json!({ "forces": [force] })) }));
    fly.run(seconds);
    let mut sizes: Vec<f32> = fly.alive(0).iter().map(|p| p.look[1]).collect();
    sizes.sort_by(f32::total_cmp);
    1.0 - sizes[sizes.len() / 2]
}

#[test]
fn the_window_of_a_force_eases_it_in() {
    let eased = |x: f32| x * x * (3.0 - 2.0 * x);
    assert!((faded(1.0) - eased(0.25)).abs() < 0.02, "{}", faded(1.0));
    assert!((faded(2.0) - 0.5).abs() < 0.02, "{}", faded(2.0));
}
