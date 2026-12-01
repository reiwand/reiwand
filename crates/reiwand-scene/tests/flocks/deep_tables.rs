use super::*;

fn rows(depth: Json, depth_speed: Json) -> Json {
    json!({ "end": "stop", "period": 0, "time": [0, 0], "offset": [[0, 0], [0, 0]],
        "velocity": [[0, 0], [0, 0]], "size": [4, 4], "life": [10, 10], "rotation": [0, 0], "spin": [0, 0],
        "frame": [0, 0], "color": [[1, 1, 1], [1, 1, 1]], "alpha": [1, 1], "random": [0, 0],
        "depth": depth, "depth_speed": depth_speed })
}

fn system(births: Json, more: Json) -> Json {
    let mut s = still(json!({ "emitters": [{ "shape": { "point": [960, 333.3] }, "births": births }],
        "forces": [{ "gravity": { "plane": [0, 100], "depth": 0 } }] }));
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

const DEPTH: &str = r#"{ "perspective": { "focal": 500, "near": 5, "drag": "plane" } }"#;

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

fn engine(center: [f32; 2], depth: f32) -> Json {
    json!({ "shape": { "sphere": { "center": center, "depth": depth, "radius": [0, 0, 0], "inner": 0, "sign": [0, 0, 0] } },
        "births": "engine", "bursts": [{ "count": 1, "at": 0 }], "rate": 0 })
}

fn flown(systems: Json) -> Vec<Particle> {
    let scene = Scene::load(&scene(systems), &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
    let mut fly = Fly::new(Runtime::new(Arc::new(scene), Values::new()));
    fly.run(2.0);
    let mut all = fly.alive(0);
    all.sort_by(|a, b| a.depth[0].total_cmp(&b.depth[0]));
    all
}

#[test]
fn rows_in_depth_move_and_are_seen_like_the_same_births_drawn_by_the_engine() {
    let deep: Json = serde_json::from_str(DEPTH).unwrap();
    let mut table = rows(json!([-250, 500]), json!([0, 0]));
    table["offset"] = json!([[200, -200], [-200, -200]]);
    let mut written = system(table, deep.clone());
    written["emitters"][0]["shape"] = json!({ "point": [960, 540] });
    let mut drawn = system(json!("engine"), deep);
    drawn["emitters"] = json!([engine([1160.0, 340.0], -250.0), engine([760.0, 340.0], 500.0)]);
    let (rows, births) = (flown(json!({ "a": written })), flown(json!({ "a": drawn })));
    assert_eq!(rows.len(), 2, "{rows:?}");
    for (r, b) in rows.iter().zip(&births) {
        assert!(r.pos == b.pos && r.vel == b.vel && r.depth == b.depth && r.age == b.age, "{r:?} {b:?}");
    }
    let seen = |p: &Particle| 540.0 + (p.pos[1] - 540.0) * 500.0 / (500.0 + p.depth[0]);
    assert!(seen(&rows[0]) < seen(&rows[1]) && rows[0].pos[1] > 340.0 + 150.0, "{rows:?}");
}
