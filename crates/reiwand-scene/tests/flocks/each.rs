use super::*;

/// The reference records a child with a prewarm of 4.55 s per instance: when its parent particle is born, four
/// children, 60 px apart (1 s of their own speed), already formed; the next one 26 frames later.
fn parent() -> Json {
    still(
        json!({ "capacity": 4, "emitters": [{ "shape": { "point": [100, 50] }, "bursts": [{ "count": 1 }] }],
        "init": { "life": [100, 100], "speed": [0, 0], "size": [2, 2] },
        "children": [{ "system": "b", "on": "follow", "prewarm_each": 4.55 }] }),
    )
}

fn child() -> Json {
    still(json!({ "capacity": 40, "emitters": [{ "shape": { "point": [0, 0] }, "rate": 1 }],
        "init": { "life": [100, 100], "speed": [60, 60], "angle": [0, 0], "size": [2, 2] } }))
}

fn counts(frames: usize) -> (Vec<usize>, Vec<Particle>) {
    let mut fly = Fly::of(json!({ "a": parent(), "b": child() }));
    let mut seen = vec![];
    let mut group = vec![];
    for _ in 0..frames {
        fly.frame(1.0 / 60.0);
        let now = fly.alive(1);
        if group.is_empty() && !now.is_empty() {
            group = now.clone();
        }
        seen.push(now.len());
    }
    (seen, group)
}

#[test]
fn a_follow_child_is_born_with_its_trail_already_formed() {
    let (seen, group) = counts(120);
    let first = seen.iter().position(|n| *n > 0).expect("the children are born");
    assert_eq!(first, 1, "in the step after their parent particle, with no step without them: {seen:?}");
    assert_eq!(seen[first], 4, "four of the 4.55 seconds at one a second: {seen:?}");
    let mut x: Vec<f32> = group.iter().map(|p| p.pos[0]).collect();
    x.sort_by(f32::total_cmp);
    let gaps: Vec<f32> = x.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(gaps.iter().all(|g| (g - 60.0).abs() < 0.01), "one second of their speed apart: {x:?}");
    let ages: Vec<f32> = x.iter().map(|x| (x - 100.0) / 60.0).collect();
    assert!((ages[0] - 0.5667).abs() < 0.05 && (ages[3] - 3.5667).abs() < 0.05, "ages in seconds: {ages:?}");
    assert!(group.iter().all(|p| (p.pos[1] - 50.0).abs() < 1e-3), "on the parent");
    let next = seen.iter().position(|n| *n == 5).expect("the next one is born");
    assert!((26..=28).contains(&(next - first)), "the phase left by the advance carries over: {next}");
}

#[test]
fn without_the_advance_the_first_child_waits_a_second() {
    let mut zero = parent();
    zero["children"][0]["prewarm_each"] = json!(0.0);
    let mut fly = Fly::of(json!({ "a": zero, "b": child() }));
    let mut seen = vec![];
    for _ in 0..90 {
        fly.frame(1.0 / 60.0);
        seen.push(fly.alive(1).len());
    }
    assert_eq!(seen.iter().position(|n| *n > 0), Some(60), "{seen:?}");
}

#[test]
fn the_advance_is_refused_where_it_cannot_be_measured_or_kept_in_budget() {
    let load = |system: Json, child: Json| {
        let text = json!({ "schema": SCHEMA, "canvas": { "size": [200, 100] }, "layers": layer("a"),
            "particles": prefill::all(json!({ "a": system, "b": child })) });
        Scene::load(&reiwand_fill::whole(&text.to_string()), &BTreeMap::new())
            .map(|_| ())
            .map_err(|e| e.to_string())
    };
    assert!(load(parent(), child()).is_ok());
    let mut spawn = parent();
    spawn["children"][0]["on"] = json!("spawn");
    assert!(load(spawn, child()).unwrap_err().contains("/particles/a/children/0/prewarm_each"));
    let mut long = parent();
    long["children"][0]["prewarm_each"] = json!(10.5);
    assert!(load(long, child()).is_err());
    let mut many = child();
    many["emitters"][0]["rate"] = json!(50);
    assert!(load(parent(), many).unwrap_err().contains("prewarm_each"), "50 a second for 4.55 s is over 100");
}
