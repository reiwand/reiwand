use super::*;

#[test]
fn a_slowed_layer_takes_one_step_of_its_scale_on_every_frame() {
    let slow = still(json!({ "emitters": [{ "shape": { "point": [100, 50] }, "rate": 3 }],
        "init": { "life": [20, 20], "speed": [0, 0], "size": [2, 2] } }));
    let tuned = prefill::instance(json!({ "time_scale": 0.4 }));
    let layers = json!([{ "id": "p", "type": "particles", "system": "a", "instance": tuned }]);
    let mut fly = Fly::new(runtime(json!({ "a": slow }), layers));
    fly.frame(0.0);
    let mut before = f32::NAN;
    for n in 2..31 {
        fly.frame(1.0 / 60.0);
        let swarm = fly.rt.swarm(0).unwrap();
        let clock = swarm.sim(swarm.count() - 1, 0).clock;
        let end = clock[1] + clock[0];
        assert!(end != before, "frame {n} takes a step");
        before = end;
        assert!((clock[0] - 0.4 * STEP).abs() < 1e-6, "frame {n}: {}", clock[0]);
        assert!((end - 0.4 * STEP * n as f32).abs() < 1e-4, "frame {n} ends at {end}");
    }
}

fn first_frame_warming(scale: f64, prewarm: f64) -> (usize, bool) {
    let tuned = prefill::instance(json!({ "time_scale": scale }));
    let layers = json!([{ "id": "p", "type": "particles", "system": "a", "instance": tuned }]);
    let mut fly = Fly::new(runtime(json!({ "a": still(json!({ "prewarm": prewarm })) }), layers));
    fly.frame(0.0);
    let swarm = fly.rt.swarm(0).unwrap();
    (swarm.count(), swarm.warming)
}

#[test]
fn a_first_step_as_long_as_a_prewarm_step_is_not_a_prewarm() {
    assert_eq!(first_frame_warming(4.0, 0.0), (1, false), "four times faster, no prewarm");
    assert_eq!(first_frame_warming(1.0, 1.0), (15, true), "a prewarm of one second");
    assert_eq!(first_frame_warming(4.0, 1.0), (15, true), "both");
}
