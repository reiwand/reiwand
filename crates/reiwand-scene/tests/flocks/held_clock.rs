use super::*;

fn field(drift: f32, clock: &str, prewarm: f32) -> Fly {
    let noise = json!({ "strength": { "min": 200, "max": 200 }, "phase": { "min": 0, "max": 0 }, "scale": 0.01,
        "drift": drift, "mask": [1, 1, 0], "sample_y": "up", "sample_depth": "away", "clock": clock });
    let system = still(json!({ "capacity": 12, "prewarm": prewarm,
        "emitters": [{ "shape": { "point": [100, 50] }, "rate": 6 }],
        "init": { "life": [2, 2], "speed": [0, 0], "size": [2, 2] }, "forces": [{ "noise_field": noise }] }));
    let mut fly = Fly::of(json!({ "a": system }));
    fly.frame(0.0);
    fly
}

fn places(fly: &Fly) -> Vec<[f32; 2]> {
    fly.alive(0).iter().map(|p| p.pos).collect()
}

fn moved(fly: &Fly) -> Vec<f32> {
    let swarm = fly.rt.swarm(0).unwrap();
    (0..swarm.count()).map(|j| swarm.sim(j, 0).forces[1][3]).collect()
}

#[test]
fn a_field_that_starts_its_clock_with_the_first_frame_stays_still_for_the_whole_prewarm() {
    let held = field(100.0, "after_prewarm", 1.0);
    let still = field(0.0, "with_prewarm", 1.0);
    assert_eq!(fly_count(&held), 6);
    assert_eq!(places(&held), places(&still), "the prewarm walks a field that does not drift");
    assert!(moved(&held).iter().all(|m| *m == 0.0), "{:?}", moved(&held));
    let running = field(100.0, "with_prewarm", 1.0);
    assert_ne!(places(&running), places(&held), "today's clock drifts during the prewarm");
}

#[test]
fn after_the_prewarm_the_clock_counts_the_shown_time_only() {
    let mut held = field(100.0, "after_prewarm", 1.0);
    held.frame(1.0 / 60.0);
    assert_eq!(moved(&held), [0.0]);
    held.frame(1.0 / 60.0);
    let got = moved(&held);
    assert!(got.len() == 1 && (got[0] - 1.0 / 60.0).abs() < 1e-6, "{got:?}");
    let mut running = field(100.0, "with_prewarm", 1.0);
    running.frame(1.0 / 60.0);
    let got = moved(&running);
    assert!(got.len() == 1 && (got[0] - 1.0).abs() < 1e-4, "today's clock counts the prewarm: {got:?}");
}

#[test]
fn without_a_prewarm_both_clocks_move_the_particles_alike() {
    let mut a = field(100.0, "after_prewarm", 0.0);
    let mut b = field(100.0, "with_prewarm", 0.0);
    a.run(1.5);
    b.run(1.5);
    assert!(fly_count(&a) > 5);
    assert_eq!(places(&a), places(&b));
}

fn fly_count(fly: &Fly) -> usize {
    fly.alive(0).len()
}
