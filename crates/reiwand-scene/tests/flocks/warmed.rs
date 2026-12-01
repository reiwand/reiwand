use super::*;

fn kin(warm: [f32; 2], rate: f32, on: &str) -> (usize, usize) {
    let life = json!({ "life": [30, 30], "speed": [0, 0], "size": [2, 2] });
    let flow = |r: f32| json!([{ "shape": { "point": [100, 50] }, "rate": r }]);
    let root = still(json!({ "prewarm": warm[0], "emitters": flow(rate), "init": life,
        "children": [{ "system": "b", "on": on }] }));
    let made = match on {
        "static" => flow(30.0),
        _ => json!([{ "shape": { "point": [0, 0] }, "bursts": [{ "count": 1 }] }]),
    };
    let child = still(json!({ "prewarm": warm[1], "emitters": made, "init": life }));
    let mut fly = Fly::of(json!({ "a": root, "b": child }));
    fly.frame(0.0);
    (fly.alive(0).len(), fly.alive(1).len())
}

fn about(n: usize, want: usize) -> bool {
    n.abs_diff(want) <= 3
}

#[test]
fn each_system_of_a_flock_warms_for_its_own_prewarm() {
    let (_, alone) = kin([0.0, 2.0], 0.0, "static");
    assert!(about(alone, 60), "a warm child under a cold root: {alone}");
    let (root, child) = kin([1.0, 2.0], 30.0, "static");
    assert!(about(root, 30) && about(child, 60), "root {root}, child {child}");
}

#[test]
fn a_child_is_never_colder_than_the_system_it_hangs_from() {
    let (_, child) = kin([2.0, 0.0], 0.0, "static");
    assert!(about(child, 60), "a child without prewarm warms with its root: {child}");
    let (root, kids) = kin([2.0, 0.0], 30.0, "spawn");
    assert!(about(root, 60) && about(kids, 60), "root {root}, kids {kids}");
    let (root, kids) = kin([0.0, 2.0], 30.0, "spawn");
    assert!(root <= 2 && kids <= 2, "a hatched child is born only from its host: {root} {kids}");
}

fn trailing(warm: [f32; 2]) -> (usize, usize) {
    let life = json!({ "life": [30, 30], "speed": [0, 0], "size": [2, 2] });
    let flow = |r: f32| json!([{ "shape": { "point": [100, 50] }, "rate": r }]);
    let root = still(json!({ "prewarm": warm[0], "emitters": flow(1000.0), "capacity": 1, "init": life,
        "children": [{ "system": "b", "on": "follow" }] }));
    let child = still(json!({ "prewarm": warm[1], "emitters": flow(30.0), "init": life }));
    let mut fly = Fly::of(json!({ "a": root, "b": child }));
    fly.frame(0.0);
    (fly.alive(0).len(), fly.alive(1).len())
}

#[test]
fn a_child_that_follows_is_no_older_than_the_particle_it_follows() {
    let (root, kids) = trailing([2.0, 0.0]);
    assert!(root == 1 && kids >= 55, "a warm root gives its follower a full start: {root} {kids}");
    let (root, kids) = trailing([0.0, 2.0]);
    assert!(root <= 1 && kids <= 2, "its own prewarm gains a follower nothing: {root} {kids}");
}
