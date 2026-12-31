use super::*;

struct Counted(std::rc::Rc<std::cell::RefCell<Vec<(String, u64)>>>);

impl BirthInputs for Counted {
    fn birth(&mut self, asked: &BirthAsked<'_>) -> BirthGiven {
        self.0.borrow_mut().push((asked.system.to_owned(), asked.count));
        BirthGiven::default()
    }
}

fn asked(systems: Json, seconds: f64) -> (Vec<(String, u64)>, Vec<Vec<Particle>>) {
    let rows = std::rc::Rc::default();
    let flown = |inputs: Option<Box<dyn BirthInputs>>| {
        let mut fly = Fly::of(systems.clone());
        fly.inputs = inputs;
        fly.frame(0.0);
        (0..(seconds * 60.0).round() as usize).for_each(|_| _ = fly.frame(1.0 / 60.0));
        (0..fly.clouds.len()).map(|part| fly.alive(part)).collect::<Vec<_>>()
    };
    let (own, told) = (flown(None), flown(Some(Box::new(Counted(std::rc::Rc::clone(&rows))))));
    assert_eq!(own, told, "asking moves no particle");
    (rows.take(), own)
}

fn dots(capacity: u32, emitter: Json) -> Json {
    still(json!({ "capacity": capacity, "emitters": [emitter], "init": { "life": [0.3, 0.3] } }))
}

fn bursts(counts: [(u32, f64); 2]) -> Json {
    let burst = |(count, at): (u32, f64)| json!({ "count": count, "at": at });
    json!({ "shape": { "point": [100, 50] }, "bursts": [burst(counts[0]), burst(counts[1])] })
}

#[test]
fn a_burst_above_the_capacity_asks_every_birth_and_keeps_the_count_of_the_next_ones() {
    for capacity in [10, 30] {
        let (rows, alive) = asked(json!({ "a": dots(capacity, bursts([(25, 0.1), (5, 0.5)])) }), 0.55);
        let counts: Vec<u64> = rows.iter().map(|(_, count)| *count).collect();
        assert_eq!(counts, (0..30).collect::<Vec<u64>>(), "capacity {capacity}");
        assert_eq!(alive[0].len(), 5);
    }
}

#[test]
fn a_steady_rate_above_the_capacity_asks_every_birth_it_owes() {
    let rate = |capacity| {
        let emitter = json!({ "shape": { "point": [100, 50] }, "rate": 600 });
        asked(json!({ "a": dots(capacity, emitter) }), 0.1).0.len()
    };
    assert_eq!(rate(4), rate(400));
    assert!(rate(4) >= 59, "{}", rate(4));
}

#[test]
fn the_births_a_step_may_not_take_are_asked_when_the_capacity_drops_them() {
    let held = |capacity| {
        let emitter =
            json!({ "shape": { "point": [100, 50] }, "bursts": [{ "count": 40 }], "max_per_step": 2 });
        asked(json!({ "a": dots(capacity, emitter) }), 0.5).0.len()
    };
    assert_eq!((held(5), held(400)), (40, 40));
}

#[test]
fn a_full_child_asks_every_birth_of_every_parent() {
    for (capacity, on, births) in [(2, "spawn", 10), (20, "spawn", 10), (2, "death", 5), (20, "death", 5)] {
        let mut parent = dots(10, bursts([(1, 0.1), (1, 0.5)]));
        parent["children"] = json!([{ "system": "b", "on": on }]);
        let child = dots(capacity, json!({ "shape": { "point": [0, 0] }, "bursts": [{ "count": 5 }] }));
        let (rows, alive) = asked(json!({ "a": parent, "b": child }), 0.55);
        let kids: Vec<u64> =
            rows.iter().filter(|(system, _)| system == "b").map(|(_, count)| *count).collect();
        assert_eq!(kids, (0..births).collect::<Vec<u64>>(), "capacity {capacity} on {on}");
        assert_eq!(rows.len() as u64, 2 + births);
        assert!(alive[1].len() <= capacity as usize);
    }
}
