use super::*;

const RATE: f32 = 20.0;

fn host(more: Json, each: f32) -> Json {
    let mut s = still(json!({ "capacity": 6, "emitters": [{ "shape": { "point": [100, 50] }, "rate": 7 }],
        "init": { "life": [0.5, 0.9], "speed": [30, 60], "size": [2, 2] },
        "children": [{ "system": "b", "on": "follow", "prewarm_each": each }] }));
    more.as_object().unwrap().iter().for_each(|(k, v)| s[k] = v.clone());
    s
}

fn tail(burst: u32) -> Json {
    let bursts: Vec<Json> = (burst > 0).then(|| json!({ "count": burst })).into_iter().collect();
    still(json!({ "capacity": 2000,
        "emitters": [{ "shape": { "point": [0, 0] }, "rate": RATE, "bursts": bursts }],
        "init": { "life": [100, 100], "speed": [0, 0], "size": [2, 2] } }))
}

fn kept(fly: &Fly, of: usize, each: f32, burst: u32, what: &str) -> usize {
    let (hosts, tail) = (fly.alive(of), fly.alive(of + 1));
    for h in &hosts {
        let found = tail.iter().filter(|p| p.host[1] == h.id).count() as u32;
        let owed = (RATE * (h.age + each) + 1e-3).floor() as u32 + burst;
        assert_eq!(found, owed, "{what}: a particle {} s old", h.age);
    }
    hosts.iter().filter(|h| h.age == 0.0).count()
}

#[test]
fn every_particle_has_its_trail_and_its_burst_in_the_step_it_is_born() {
    let first = json!([{ "shape": { "point": [100, 50] }, "rate": 0, "bursts": [{ "count": 3 }] }]);
    let crowd = json!([{ "shape": { "point": [100, 50] }, "rate": 200 }]);
    for (what, more) in [
        ("one after another", json!({})),
        ("in the first step of the scene", json!({ "emitters": first })),
        ("with its capacity full", json!({ "emitters": crowd, "capacity": 3 })),
        ("with the system prewarmed", json!({ "prewarm": 2 })),
    ] {
        for (each, burst) in [(0.5, 0), (0.0, 4), (0.26, 2)] {
            for fps in [60.0, 30.0] {
                let mut fly = Fly::of(json!({ "a": host(more.clone(), each), "b": tail(burst) }));
                let mut born = 0;
                for _ in 0..90 {
                    fly.frame(1.0 / fps);
                    born += kept(&fly, 0, each, burst, what);
                }
                assert!(born >= 3, "{what} at {fps}: {born} births seen");
            }
        }
    }
}

#[test]
fn a_particle_of_a_trail_is_born_with_what_it_owes_for_its_own_age() {
    let mut middle = tail(0);
    middle["children"] = json!([{ "system": "c", "on": "follow", "prewarm_each": 0.1 }]);
    let mut fly = Fly::of(json!({ "a": host(json!({}), 0.3), "b": middle, "c": tail(2) }));
    for _ in 0..90 {
        fly.frame(1.0 / 60.0);
        kept(&fly, 1, 0.1, 2, "a trail on a trail");
    }
}

#[test]
fn the_trail_is_as_old_at_birth_as_the_moment_each_one_was_owed() {
    let mut fly = Fly::of(json!({ "a": host(json!({}), 0.5), "b": tail(0) }));
    while fly.alive(0).is_empty() {
        fly.frame(1.0 / 60.0);
    }
    let mut ages: Vec<f32> = fly.alive(1).iter().map(|p| p.age).collect();
    ages.sort_by(f32::total_cmp);
    assert_eq!(ages.len(), 10);
    assert!(ages.iter().enumerate().all(|(k, a)| (a - k as f32 / RATE).abs() < 1e-5), "{ages:?}");
}
