use super::*;
use std::cell::RefCell;
use std::rc::Rc;

type Asked = Rc<RefCell<Vec<(String, usize, u64, Option<u32>)>>>;

struct Told(Asked, fn(&BirthAsked<'_>) -> BirthGiven);

impl BirthInputs for Told {
    fn birth(&mut self, asked: &BirthAsked<'_>) -> BirthGiven {
        self.0.borrow_mut().push((asked.system.to_owned(), asked.emitter, asked.count, asked.parent));
        (self.1)(asked)
    }
}

fn two_emitters() -> Json {
    let point = |x: i32, count: u32| json!({ "shape": { "point": [x, 50] }, "bursts": [{ "count": count }] });
    json!({ "a": still(json!({ "emitters": [point(40, 3), point(160, 2)],
        "init": { "life": [1, 9], "speed": [5, 30], "size": [1, 6], "rotation": [0, 90], "spin": [-40, 40] } })) })
}

fn flown(answer: Option<fn(&BirthAsked<'_>) -> BirthGiven>) -> (Vec<Particle>, Asked) {
    let asked = Asked::default();
    let mut fly = Fly::of(two_emitters());
    fly.inputs = answer.map(|a| Box::new(Told(asked.clone(), a)) as Box<dyn BirthInputs>);
    fly.frame(0.0);
    fly.frame(0.1);
    (fly.alive(0), asked)
}

#[test]
fn a_source_that_answers_nothing_changes_no_particle() {
    let (own, _) = flown(None);
    let (same, asked) = flown(Some(|_| BirthGiven::default()));
    assert_eq!(own, same);
    let asked: Vec<_> = asked.borrow().iter().map(|(s, e, n, p)| (s.clone(), *e, *n, *p)).collect();
    let row = |e: usize, n: u64| ("a".to_owned(), e, n, None);
    assert_eq!(asked, [row(0, 0), row(0, 1), row(0, 2), row(1, 0), row(1, 1)]);
}

#[test]
fn every_birth_takes_the_values_it_is_given() {
    let (own, _) = flown(None);
    let (given, _) = flown(Some(|asked| BirthGiven {
        place: (asked.emitter == 0).then_some([asked.count as f32, 7.0, 3.0]),
        speed: (asked.emitter == 0).then_some([0.0, 0.0, 0.0]),
        size: (asked.emitter == 0).then_some(4.5),
        turn: (asked.emitter == 0).then_some(12.0),
        turn_speed: (asked.emitter == 0).then_some(0.0),
        life: (asked.emitter == 0).then_some(8.0),
        tilt: (asked.emitter == 0).then_some([0.25, 0.5, 0.75, 2.0]),
        ..BirthGiven::default()
    }));
    let (ours, theirs): (Vec<&Particle>, Vec<&Particle>) = given.iter().partition(|p| p.life == 8.0);
    let mut xs: Vec<f32> = ours.iter().map(|p| p.pos[0]).collect();
    xs.sort_by(f32::total_cmp);
    assert_eq!(xs, [40.0, 41.0, 42.0]);
    assert!(ours.iter().all(|p| p.pos[1] == 57.0 && p.depth == [3.0, 0.0] && p.vel == [0.0; 2]));
    assert!(ours.iter().all(|p| p.size == 4.5 && p.rot == 12.0 && p.spin == 0.0));
    assert!(ours.iter().all(|p| p.tilt[..3] == [0.25, 0.5, 0.75] && p.tilt[3] < 1.0 && p.tilt[3] > 0.99));
    let untouched: Vec<&Particle> = own.iter().filter(|p| p.pos[0] > 100.0).collect();
    assert_eq!(theirs.len(), 2);
    assert!(theirs.iter().all(|p| untouched.contains(p)));
}

#[test]
fn the_draws_of_colour_and_frame_can_be_given() {
    let system =
        still(json!({ "emitters": [{ "shape": { "point": [100, 50] }, "bursts": [{ "count": 40 }] }],
        "init": { "color": ["#000000", "#ffffff"], "frame": [0, 10] } }));
    let born = |inputs: Option<Box<dyn BirthInputs>>| {
        let mut fly = Fly::of(json!({ "a": system.clone() }));
        fly.inputs = inputs;
        fly.frame(0.0);
        fly.alive(0)
    };
    let own = born(None);
    assert!(own.iter().any(|p| p.color[0] < 0.4) && own.iter().any(|p| p.color[0] > 0.6));
    let told = Told(Asked::default(), |_| BirthGiven {
        colour_draw: Some(0.5),
        frame_draw: Some(0.2),
        ..BirthGiven::default()
    });
    let given = born(Some(Box::new(told)));
    assert!(given.iter().all(|p| (p.color[0] - 0.5).abs() < 1e-5 && (p.frame - 2.0).abs() < 1e-5));
    let key = |p: &Particle| (p.id, p.pos, p.vel, p.life, p.size);
    assert_eq!(own.iter().map(key).collect::<Vec<_>>(), given.iter().map(key).collect::<Vec<_>>());
}
