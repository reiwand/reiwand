use super::*;

pub(super) fn table(n: usize) -> Json {
    json!({ "end": "stop", "period": 0,
        "time": (0..n).map(|k| k as f32 * 0.5).collect::<Vec<_>>(),
        "offset": vec![[0, 0]; n], "velocity": vec![[0, 0]; n], "size": vec![4; n], "life": vec![2; n],
        "rotation": vec![0; n], "spin": vec![0; n], "frame": vec![0; n], "color": vec![[1, 1, 1]; n],
        "alpha": vec![1; n], "random": vec![0.5; n], "depth": vec![0; n], "depth_speed": vec![0; n] })
}

pub(super) fn tabled(births: Json, more: Json) -> Json {
    let mut s = still(json!({ "emitters": [{ "shape": { "point": [100, 50] }, "births": births }] }));
    more.as_object().unwrap().iter().for_each(|(k, v)| s[k] = v.clone());
    s
}

pub(super) fn issues(systems: Json) -> Vec<Issue> {
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [200, 100] }, "layers": layer("a"),
        "particles": prefill::all(systems) });
    Scene::from_json(&reiwand_fill::whole(&text.to_string())).unwrap().validate(&BTreeMap::new())
}

fn found(issues: &[Issue], path: &str) -> bool {
    issues.iter().any(|i| match i {
        Issue::Births(p)
        | Issue::BirthColumn(p)
        | Issue::BirthOrder(p)
        | Issue::BornChild(p)
        | Issue::Empty(p) => p.ends_with(path),
        Issue::Range { path: p, .. } | Issue::TooMany { path: p, .. } => p.ends_with(path),
        _ => false,
    })
}

#[test]
fn a_table_of_births_is_a_feature_of_its_own() {
    assert!(issues(json!({ "a": tabled(table(3), json!({})) })).is_empty());
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [200, 100] }, "layers": layer("a"),
        "particles": prefill::all(json!({ "a": tabled(table(3), json!({})) })) });
    let scene = Scene::from_json(&reiwand_fill::whole(&text.to_string())).unwrap();
    assert!(scene.features().contains("particle_births"), "{:?}", scene.features());
}

#[test]
fn an_emitter_with_a_table_takes_no_rate_bursts_or_timing() {
    let mut s = tabled(table(2), json!({}));
    let e = &mut s["emitters"][0];
    (e["rate"], e["bursts"], e["duration"]) = (json!(5), json!([{ "count": 1 }]), json!(3));
    (e["periodic"], e["max_per_step"], e["audio_gate"]) =
        (json!({ "on": [1, 1], "off": [1, 1] }), json!(4), json!(true));
    e["shape"] = json!({ "circle": { "center": [100, 50], "radius": 4 } });
    let found_all = issues(json!({ "a": s }));
    for field in ["shape", "rate", "bursts", "duration", "periodic", "max_per_step", "audio_gate"] {
        assert!(found(&found_all, &format!("/emitters/0/{field}")), "{field}: {found_all:?}");
    }
}

#[test]
fn a_table_has_one_value_per_birth_in_order_and_within_range() {
    let mut short = table(3);
    short["size"] = json!([4, 4]);
    assert!(found(&issues(json!({ "a": tabled(short, json!({})) })), "/births/size"));
    let mut back = table(3);
    back["time"] = json!([0, 1, 0.5]);
    assert!(found(&issues(json!({ "a": tabled(back, json!({})) })), "/births/time/2"));
    let mut wide = table(2);
    (wide["random"], wide["life"]) = (json!([0.5, 1.0]), json!([2, 0]));
    let wrong = issues(json!({ "a": tabled(wide, json!({})) }));
    assert!(found(&wrong, "/births/random/1") && found(&wrong, "/births/life/1"), "{wrong:?}");
    assert!(found(&issues(json!({ "a": tabled(table(0), json!({})) })), "/births/time"));
    assert!(found(&issues(json!({ "a": tabled(table(MAX_BIRTHS + 1), json!({})) })), "/births/time"));
}

#[test]
fn a_repeated_table_needs_a_period_that_does_not_overlap_it() {
    let mut stop = table(3);
    stop["period"] = json!(2);
    assert!(found(&issues(json!({ "a": tabled(stop, json!({})) })), "/births/period"));
    let mut tight = table(3);
    (tight["end"], tight["period"]) = (json!("repeat"), json!(0.5));
    assert!(found(&issues(json!({ "a": tabled(tight, json!({})) })), "/births/period"));
    let mut loose = table(3);
    (loose["end"], loose["period"]) = (json!("repeat"), json!(1.5));
    assert!(issues(json!({ "a": tabled(loose, json!({})) })).is_empty());
}

#[test]
fn a_system_with_a_table_draws_nothing_the_table_does_not_hold() {
    let init = json!({ "life": [10, 10], "speed": [0, 0], "size": [2, 2], "radial": [1, 2],
        "tilt": { "angle": [[0, 0], [10, 10]], "angle_exponent": 1.0, "spin": [[0, 0], [0, 0]] } });
    let wrong = issues(json!({ "a": tabled(table(2), json!({ "init": init })) }));
    assert!(found(&wrong, "/init/radial") && !found(&wrong, "/init/tilt"), "{wrong:?}");
}

#[test]
fn a_child_born_from_its_parent_cannot_carry_a_table_and_a_scene_holds_a_limited_number() {
    let parent = still(json!({ "children": [{ "system": "b", "on": "death" }] }));
    let wrong = issues(json!({ "a": parent, "b": tabled(table(2), json!({})) }));
    assert!(found(&wrong, "/children/0/system"), "{wrong:?}");
    let many: Json = (0..5).map(|k| (format!("s{k}"), tabled(table(MAX_BIRTHS), json!({})))).collect();
    assert!(issues(many).iter().any(|i| matches!(i, Issue::TooMany { path, .. } if path == "/particles")));
}

fn three() -> Json {
    json!({ "end": "stop", "period": 0, "time": [0, 0.5, 1.0],
        "offset": [[10, 0], [-20, 5], [0, -30]], "velocity": [[0, 0], [0, 0], [60, 0]],
        "size": [4, 6, 8], "life": [5, 5, 5], "rotation": [0, 45, 90], "spin": [0, 0, 0],
        "frame": [0, 0, 0], "color": [[1, 0, 0], [0, 1, 0], [0, 0, 1]], "alpha": [1, 0.5, 0.25],
        "random": [0.1, 0.5, 0.9], "depth": [0, 0, 0], "depth_speed": [0, 0, 0] })
}

fn flown(births: Json, clock: Json, seconds: f64) -> Vec<Particle> {
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [200, 100] }, "layers": layer("a"),
        "particles": prefill::all(json!({ "a": tabled(births, json!({})) })), "clock": clock });
    let scene = Scene::load(&reiwand_fill::whole(&text.to_string()), &BTreeMap::new())
        .unwrap_or_else(|e| panic!("{e}"));
    let mut fly = Fly::new(Runtime::new(Arc::new(scene), Values::new()));
    fly.run(seconds);
    let mut alive = fly.alive(0);
    alive.sort_by(|a, b| a.size.total_cmp(&b.size));
    alive
}

#[test]
fn three_rows_give_three_particles_where_and_when_they_say_on_any_seed() {
    let early = flown(three(), json!({}), 0.6);
    assert_eq!(early.len(), 2, "{early:?}");
    assert!(near(early[0].pos, [110.0, 50.0], 1e-3) && early[0].color == [1.0, 0.0, 0.0, 1.0], "{early:?}");
    assert!(
        near(early[1].pos, [80.0, 55.0], 1e-3) && early[1].rot == 45.0 && early[1].rand == 0.5,
        "{early:?}"
    );
    let all = flown(three(), json!({}), 1.5);
    assert_eq!(all.len(), 3, "{all:?}");
    assert!(
        (all[2].pos[0] - (100.0 + 60.0 * 0.5)).abs() < 1.5 && (all[2].pos[1] - 20.0).abs() < 1e-3,
        "{all:?}"
    );
    let other = flown(three(), json!({ "seed": 77 }), 1.5);
    let place = |ps: &[Particle]| ps.iter().map(|p| (p.pos, p.size, p.color, p.rand)).collect::<Vec<_>>();
    assert_eq!(place(&all), place(&other));
}

#[test]
fn a_repeated_table_starts_over_every_period_and_a_stopped_one_does_not() {
    let mut again = three();
    (again["end"], again["period"]) = (json!("repeat"), json!(2));
    assert_eq!(flown(again.clone(), json!({}), 2.6).len(), 5);
    assert_eq!(flown(three(), json!({}), 2.6).len(), 3);
}

#[test]
fn a_birth_between_steps_moves_from_its_own_instant() {
    let mut two = three();
    for (k, v) in [
        ("time", json!([1.0, 1.01])),
        ("offset", json!([[0, 0], [0, 0]])),
        ("velocity", json!([[60, 0], [60, 0]])),
        ("size", json!([4, 6])),
        ("life", json!([5, 5])),
        ("rotation", json!([0, 0])),
        ("spin", json!([0, 0])),
        ("frame", json!([0, 0])),
        ("color", json!([[1, 1, 1], [1, 1, 1]])),
        ("alpha", json!([1, 1])),
        ("random", json!([0, 0])),
        ("depth", json!([0, 0])),
        ("depth_speed", json!([0, 0])),
    ] {
        two[k] = v;
    }
    let pair = flown(two, json!({}), 1.5);
    assert!((pair[0].pos[0] - pair[1].pos[0] - 0.6).abs() < 1e-3, "{pair:?}");
}

#[test]
fn every_emitter_writes_where_its_births_come_from() {
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [200, 100] }, "layers": layer("a"),
        "particles": prefill::all(json!({ "a": still(json!({})) })) });
    let whole: Json = serde_json::from_str(&reiwand_fill::whole(&text.to_string())).unwrap();
    assert_eq!(whole["particles"]["a"]["emitters"][0]["births"], json!("engine"));
    assert!(Scene::load(&whole.to_string(), &BTreeMap::new()).is_ok());
    for wrong in [None, Some(json!(null)), Some(json!("scene")), Some(json!([]))] {
        let mut doc = whole.clone();
        let e = doc["particles"]["a"]["emitters"][0].as_object_mut().unwrap();
        match &wrong {
            None => drop(e.remove("births")),
            Some(v) => drop(e.insert("births".into(), v.clone())),
        }
        let said = Scene::load(&doc.to_string(), &BTreeMap::new()).map(|_| ()).unwrap_err().to_string();
        assert!(said.contains("births"), "{wrong:?}: {said}");
    }
    let mut short = whole.clone();
    short["particles"]["a"]["emitters"][0]["births"] = three();
    short["particles"]["a"]["emitters"][0]["births"].as_object_mut().unwrap().remove("alpha");
    let said = Scene::load(&short.to_string(), &BTreeMap::new()).map(|_| ()).unwrap_err().to_string();
    assert!(said.contains("alpha"), "{said}");
}
