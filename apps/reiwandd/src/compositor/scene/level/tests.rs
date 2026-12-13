use super::super::{SceneSpec, SceneState};
use crate::compositor::power::Power;
use crate::scenes::ScenePack;
use reiwand_core::QualityChoice;
use reiwand_scene::{Quality, Remembered, Scene, Tier};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn snowfall(quality: Option<QualityChoice>) -> SceneSpec {
    let scene = Scene::from_json(include_str!("../../../../../../scenes/snowfall/scene.json")).unwrap();
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../../scenes/snowfall/manifest.json")).unwrap();
    let properties = serde_json::from_value(manifest["properties"].clone()).unwrap();
    let pack = Arc::new(ScenePack::bare(scene, properties, Vec::new()));
    let values = pack.props.values(&[]);
    SceneSpec {
        values,
        pack,
        extra: Vec::new(),
        clips: Vec::new(),
        hold: None,
        drafted: false,
        heard: 1.0,
        moving: false,
        quality,
        span: None,
        fit: reiwand_core::Fit::Fill,
    }
}

fn level(state: &SceneState) -> (&'static str, &'static str) {
    (state.quality().quality, state.quality().reason)
}

struct Fed {
    state: SceneState,
    at: Instant,
    sample: u64,
}

impl Fed {
    fn new(spec: SceneSpec, power: Power) -> Fed {
        let mut state = SceneState::new(spec, power);
        state.quality = state.level(power);
        Fed { state, at: Instant::now(), sample: 0 }
    }

    fn feed(&mut self, seconds: u64, ms: f64, power: Power) -> (&'static str, &'static str) {
        for _ in 0..seconds * 60 {
            (self.at, self.sample) = (self.at + Duration::from_micros(16_667), self.sample + 1);
            self.state.judge((self.sample, ms), power, 60, self.at);
            self.state.quality = self.state.level(power);
        }
        level(&self.state)
    }
}

#[test]
fn slow_frames_never_change_a_visible_scene_and_lower_it_once_unseen() {
    let mains = Power::new(Tier::T3, false, 0);
    assert_eq!(level(&SceneState::new(snowfall(None), Power::new(Tier::T3, true, 0))), ("q2", "battery"));
    let mut fed = Fed::new(snowfall(None), mains);
    assert_eq!(level(&fed.state), ("q3", "full"), "every scene starts at the highest level");
    assert_eq!(fed.feed(30, 50.0, mains), ("q3", "full"), "the level changed while the scene was seen");
    assert_eq!(fed.state.quality().verdict, "lower");
    let kept = fed.state.unseen(mains).expect("the lower level was not remembered");
    assert_eq!(kept, Remembered { level: Quality::Q2, ceiling: Quality::Q3, risen: false });
    assert_eq!(fed.feed(1, 5.0, mains), ("q2", "slow"));
    assert_eq!(fed.state.unseen(mains), None, "an unchanged level was written again");
}

#[test]
fn a_rise_waits_until_unseen_and_one_that_chokes_again_is_the_ceiling() {
    let mains = Power::new(Tier::T1, false, 0);
    let mut fed = Fed::new(snowfall(None), mains);
    fed.state.remember(Remembered { level: Quality::Q1, ..Remembered::FIRST }, mains);
    assert_eq!(fed.feed(20, 1.0, mains), ("q1", "slow"), "the level rose while the scene was seen");
    assert_eq!(fed.state.unseen(mains).map(|k| (k.level, k.risen)), Some((Quality::Q2, true)));
    assert_eq!(fed.feed(30, 50.0, mains), ("q2", "slow"));
    let ceiling = fed.state.unseen(mains).unwrap();
    assert_eq!((ceiling.level, ceiling.ceiling), (Quality::Q1, Quality::Q1));
    fed.feed(20, 1.0, mains);
    assert_eq!(fed.state.unseen(mains), None, "it rose above its ceiling");
    let battery = Power::new(Tier::T1, true, 0);
    let mut fed = Fed::new(snowfall(None), battery);
    fed.state.remember(Remembered { level: Quality::Q1, ..Remembered::FIRST }, battery);
    fed.feed(20, 1.0, battery);
    assert_eq!(fed.state.unseen(battery), None, "on battery the level rose");
}

#[test]
fn power_changes_wait_until_the_scene_is_unseen() {
    let (mains, battery) = (Power::new(Tier::T3, false, 0), Power::new(Tier::T3, true, 0));
    let mut fed = Fed::new(snowfall(None), mains);
    assert_eq!(fed.feed(1, 5.0, battery), ("q3", "full"), "unplugging changed a visible scene");
    fed.state.unseen(battery);
    assert_eq!(fed.feed(1, 5.0, battery), ("q2", "battery"));
}

#[test]
fn a_fixed_level_is_never_touched_and_warns_of_slow_frames() {
    let mains = Power::new(Tier::T3, false, 0);
    let mut fed = Fed::new(snowfall(Some(QualityChoice::Fixed(3))), mains);
    assert_eq!(fed.state.quality().automatic, "", "frames not measured yet were told as too slow");
    assert_eq!(fed.feed(30, 90.0, mains), ("q3", "user"), "slow frames moved a fixed level");
    assert_eq!(fed.state.unseen(mains), None, "a fixed level changed what is remembered");
    assert_eq!(fed.feed(1, 90.0, mains), ("q3", "user"), "a fixed level moved once unseen");
    assert_eq!(fed.state.quality().automatic, "lower", "measured slow frames at a fixed level were not told");
}

#[test]
fn a_fixed_level_over_the_estimate_warns_only_until_its_frames_are_measured_to_fit() {
    let software = Power::new(Tier::T0, false, 0);
    let mut fed = Fed::new(snowfall(Some(QualityChoice::Fixed(3))), software);
    assert!(fed.state.over.is_some_and(|(cost, budget)| cost > budget), "{:?}", fed.state.over);
    assert_eq!(fed.state.quality().automatic, "lower");
    assert_eq!(fed.feed(2, 1.0, software), ("q3", "user"));
    assert_eq!(fed.state.quality().automatic, "", "frames measured to fit still warned from the estimate");
}

#[test]
fn a_scene_far_too_slow_at_the_lowest_level_keeps_playing_in_automatic() {
    let mains = Power::new(Tier::T3, false, 0);
    let mut fed = Fed::new(snowfall(None), mains);
    fed.state.remember(Remembered { level: Quality::Q0, ..Remembered::FIRST }, mains);
    assert_eq!(fed.feed(5, 200.0, mains).0, "q0");
    assert_eq!(fed.state.quality().verdict, "lowest");
    assert!(!fed.state.still, "a visible scene stopped");
    assert_eq!(fed.state.unseen(mains), None, "the lowest level changed what is remembered");
    fed.state.level(mains);
    assert!(!fed.state.still && fed.state.quality().automatic.is_empty(), "automatic stopped a slow scene");
    assert_eq!(fed.feed(5, 200.0, mains).0, "q0", "the scene did not keep playing at the lowest level");
}

#[test]
fn a_low_battery_holds_the_lowest_level_even_over_a_fixed_choice() {
    let mains = Power::new(Tier::T3, false, 0);
    let low = Power { lowest: true, ..mains };
    let fixed = Some(QualityChoice::Fixed(3));
    assert_eq!(level(&SceneState::new(snowfall(fixed), mains)), ("q3", "user"));
    assert_eq!(level(&SceneState::new(snowfall(fixed), low)), ("q0", "user"));
    assert_eq!(level(&SceneState::new(snowfall(None), low)).0, "q0");
}
