use super::*;

const LIFE: &str = r#"{ "life": [100, 100], "speed": [0, 0], "size": [2, 2] }"#;

fn life() -> Json {
    serde_json::from_str(LIFE).unwrap()
}

fn parent(seed: u32) -> Json {
    still(
        json!({ "seed": seed, "emitters": [{ "shape": { "point": [100, 50] }, "bursts": [{ "count": 1 }] }],
        "init": life(), "children": [{ "system": "b", "on": "follow" }] }),
    )
}

fn child(seed: u32, emitter: Json) -> Json {
    still(json!({ "seed": seed, "capacity": 400, "emitters": [emitter], "init": life() }))
}

fn gaps(seed: u32, emitter: Json, steps: usize) -> (Option<usize>, Option<usize>) {
    let mut fly = Fly::of(json!({ "a": parent(seed), "b": child(seed, emitter) }));
    let (mut born, mut first) = (None, None);
    for k in 0..steps {
        fly.frame(1.0 / 60.0);
        born = born.or((!fly.alive(0).is_empty()).then_some(k));
        first = first.or((!fly.alive(1).is_empty()).then_some(k));
    }
    (born, first)
}

#[test]
fn the_first_child_of_a_follower_is_born_a_fixed_time_after_its_parent_particle_with_any_seed() {
    let at = |seed| {
        let (born, first) = gaps(seed, json!({ "shape": { "point": [0, 0] }, "rate": 1 }), 200);
        first.unwrap() - born.unwrap()
    };
    let steps: Vec<usize> = (1..=8).map(at).collect();
    assert!(steps.iter().all(|s| *s == steps[0]), "the same on every seed: {steps:?}");
    assert_eq!(steps[0], 60, "one second of 1/60 steps: {steps:?}");
}

#[test]
fn a_constant_rate_gives_the_same_count_over_time_with_any_seed() {
    let count = |seed| {
        let mut fly = Fly::of(
            json!({ "a": parent(seed), "b": child(seed, json!({ "shape": { "point": [0, 0] }, "rate": 10 })) }),
        );
        (0..300).for_each(|_| {
            fly.frame(1.0 / 60.0);
        });
        fly.alive(1).len()
    };
    let counts: Vec<usize> = (1..=6).map(count).collect();
    assert!(counts.iter().all(|c| *c == counts[0]) && (49..=51).contains(&counts[0]), "{counts:?}");
}

#[test]
fn the_immediate_bursts_of_a_follow_child_fire_when_its_parent_particle_is_born() {
    let burst = json!({ "shape": { "point": [0, 0] }, "rate": 0, "bursts": [{ "count": 4 }] });
    let mut fly = Fly::of(json!({ "a": parent(3), "b": child(3, burst) }));
    let mut seen = vec![];
    for _ in 0..200 {
        fly.frame(1.0 / 60.0);
        seen.push(fly.alive(1).len());
    }
    let first = seen.iter().position(|n| *n > 0).expect("the burst fires");
    assert_eq!(seen[first], 4, "N at the birth of the parent particle: {seen:?}");
    assert!(seen[first..].iter().all(|n| *n == 4), "and no more: {seen:?}");
}

#[test]
fn a_bound_rate_keeps_the_draw_of_each_step() {
    let props: BTreeMap<String, Property> =
        reiwand_scene::prefill::properties(serde_json::from_str(include_str!("../props.json")).unwrap());
    let first = |seed: u32| {
        let rate = json!({ "shape": { "point": [0, 0] }, "rate": { "prop": "density" } });
        let systems = json!({ "a": parent(seed), "b": child(seed, rate) });
        let text = json!({ "schema": SCHEMA, "canvas": { "size": [200, 100] }, "layers": layer("a"),
            "particles": prefill::all(systems) });
        let scene = Scene::load(&reiwand_fill::whole(&text.to_string()), &props).unwrap();
        let mut values = effective(&props, &[]);
        values.insert("density".into(), json!(1));
        let mut fly = Fly::new(Runtime::new(Arc::new(scene), values));
        (0..400)
            .map(|k| {
                fly.frame(1.0 / 60.0);
                (k, fly.alive(1).len())
            })
            .find(|(_, n)| *n > 0)
            .map(|(k, _)| k)
    };
    let steps: Vec<_> = (1..=8).map(first).collect();
    assert!(steps.iter().any(|s| *s != steps[0]), "a rate that moves is drawn: {steps:?}");
}
