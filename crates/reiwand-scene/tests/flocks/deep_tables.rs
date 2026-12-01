use super::*;

fn rows(depth: Json, depth_speed: Json) -> Json {
    json!({ "end": "stop", "period": 0, "time": [0, 0], "offset": [[0, 0], [0, 0]],
        "velocity": [[0, 0], [0, 0]], "size": [4, 4], "life": [10, 10], "rotation": [0, 0], "spin": [0, 0],
        "frame": [0, 0], "color": [[1, 1, 1], [1, 1, 1]], "alpha": [1, 1], "random": [0, 0],
        "depth": depth, "depth_speed": depth_speed })
}

fn system(births: Json, more: Json) -> Json {
    let mut s = still(json!({ "emitters": [{ "shape": { "point": [960, 333.3] }, "births": births }],
        "forces": [{ "gravity": [0, 100] }] }));
    more.as_object().unwrap().iter().for_each(|(k, v)| s[k] = v.clone());
    s
}

fn scene(systems: Json) -> String {
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [1920, 1080] }, "layers": layer("a"),
        "particles": prefill::all(systems) });
    reiwand_fill::whole(&text.to_string())
}

fn wrong(systems: Json, path: &str) -> bool {
    let issues = Scene::from_json(&scene(systems)).unwrap().validate(&BTreeMap::new());
    issues.iter().any(|i| matches!(i, Issue::Type(p) | Issue::Range { path: p, .. } if p.ends_with(path)))
}

const DEPTH: &str = r#"{ "perspective": { "focal": 500, "near": 5 } }"#;

#[test]
fn a_table_carries_a_depth_in_a_system_with_perspective() {
    let deep: Json = serde_json::from_str(DEPTH).unwrap();
    let ok = Scene::from_json(&scene(json!({ "a": system(rows(json!([-250, 500]), json!([0, 0])), deep) })));
    assert!(ok.unwrap().validate(&BTreeMap::new()).is_empty());
    assert!(wrong(json!({ "a": system(rows(json!([0, 10]), json!([0, 0])), json!({})) }), "/births/depth/1"));
    assert!(wrong(
        json!({ "a": system(rows(json!([0, 0]), json!([5, 0])), json!({})) }),
        "/births/depth_speed/0"
    ));
    let far: Json = serde_json::from_str(DEPTH).unwrap();
    assert!(wrong(json!({ "a": system(rows(json!([0, 2e5]), json!([0, 0])), far) }), "/births/depth/1"));
}

#[test]
fn rows_in_depth_fall_with_the_forces_and_are_seen_through_the_perspective() {
    let deep: Json = serde_json::from_str(DEPTH).unwrap();
    let systems = json!({ "a": system(rows(json!([-250, 500]), json!([0, 0])), deep) });
    let scene = Scene::load(&scene(systems), &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    let mut fly = Fly::new(Runtime::new(Arc::new(scene), Values::new()));
    fly.run(2.0);
    fly.frame(1.0 / 30.0);
    let mut all = fly.alive(0);
    all.sort_by(|a, b| a.depth[0].total_cmp(&b.depth[0]));
    assert!(all.len() == 2 && all[0].depth == [-250.0, 0.0] && all[1].depth == [500.0, 0.0], "{all:?}");
    let seen = |p: &Particle| 540.0 + (p.pos[1] - 540.0) * 500.0 / (500.0 + p.depth[0]);
    let (y_near, y_far) = (seen(&all[0]), seen(&all[1]));
    let fall = all[0].pos[1] - 333.3;
    assert!(
        (all[0].age - 2.0).abs() < 1e-4 && all[0].pos == all[1].pos && (fall - 200.0).abs() < 2.0,
        "{all:?}"
    );
    assert!((y_near - 526.7).abs() < 4.0 && (y_far - 536.7).abs() < 1.0, "{y_near} {y_far}");
    assert!((y_near - 333.3).abs() > 150.0 && (y_far - 633.3).abs() > 90.0, "{y_near} {y_far}");
}
