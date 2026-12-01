use reiwand_core::QualityChoice;
use reiwand_scene::{Budget, Heat, Quality, Runtime, SCHEMA, Scene, Tier, Why};
use serde_json::json;
use std::sync::Arc;

fn runtime(layers: usize) -> Runtime {
    let blur = |i: usize| json!({ "blend_space": "canvas", "id": format!("b{i}"), "type": "adjustment", "effects": [{ "effect": "blur", "params": { "radius": 30 } }] });
    let layers: Vec<_> = (0..layers).map(blur).collect();
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [960, 540] }, "layers": layers });
    Runtime::new(
        Arc::new(Scene::from_json(&reiwand_fill::whole(&text.to_string())).unwrap()),
        Default::default(),
    )
}

fn strains(tier: Tier) -> [Budget; 5] {
    let mains = Budget::new(tier, false, 60);
    let battery = Budget::new(tier, true, 60);
    let (saver, warm, hot) = (
        Budget { saver: true, ..mains },
        Budget { heat: Heat::Warm, ..mains },
        Budget { heat: Heat::Hot, ..battery },
    );
    [mains, battery, saver, warm, hot]
}

fn levels(choice: &str, tier: Tier, kept: Quality) -> Vec<(Quality, Why)> {
    let choice = QualityChoice::parse(choice).unwrap();
    strains(tier).into_iter().map(|b| Budget { choice, ..b }.level(kept)).collect()
}

#[test]
fn auto_follows_the_remembered_level_under_the_power_ceiling() {
    for tier in [Tier::T0, Tier::T1, Tier::T2, Tier::T3] {
        for kept in [Quality::Q0, Quality::Q3] {
            let auto: Vec<_> = strains(tier).into_iter().map(|b| b.limit()).collect();
            let expected: Vec<_> =
                auto.iter().map(|&(q, why)| if kept < q { (kept, Why::Slow) } else { (q, why) }).collect();
            assert_eq!(levels("auto", tier, kept), expected);
            assert!(expected.iter().all(|(_, why)| *why != Why::User));
        }
    }
}

#[test]
fn a_fixed_level_holds_on_battery_under_heat_and_whatever_was_remembered() {
    for tier in [Tier::T0, Tier::T2, Tier::T3] {
        assert_eq!(levels("q3", tier, Quality::Q0), vec![(Quality::Q3, Why::User); 5]);
        assert_eq!(levels("q0", tier, Quality::Q3), vec![(Quality::Q0, Why::User); 5]);
        let power = Budget { choice: QualityChoice::Fixed(2), heat: Heat::Hot, ..Budget::new(tier, true, 0) };
        assert_eq!((power.level(Quality::Q0).0, power.steady()), (Quality::Q2, Quality::Q2));
    }
}

#[test]
fn chosen_levels_above_what_the_card_holds_report_their_cost() {
    let heavy = runtime(6);
    let auto = Budget::new(Tier::T0, false, 60);
    assert_eq!(auto.over(&heavy, Quality::Q3), None, "the automatic choice needs no note");
    let fixed = Budget { choice: QualityChoice::Fixed(3), ..auto };
    let (cost, budget) = fixed.over(&heavy, Quality::Q3).unwrap();
    assert!(cost > budget && budget == Tier::T0.budget(), "{cost} {budget}");
    assert_eq!(
        Budget { choice: QualityChoice::Fixed(3), ..Budget::new(Tier::T3, false, 60) }
            .over(&runtime(0), Quality::Q3),
        None
    );
}

#[test]
fn only_the_automatic_choice_stops_a_scene_too_heavy_for_the_tier() {
    let (heavy, light) = (runtime(120), runtime(0));
    let budget = |choice: &str| Budget {
        choice: QualityChoice::parse(choice).unwrap(),
        ..Budget::new(Tier::T0, true, 60)
    };
    assert!(budget("auto").heavy(&heavy) && budget("auto").still(&heavy));
    assert_eq!(budget("auto").automatic(&heavy, Quality::Q0), "still");
    for choice in ["q0", "q3"] {
        let power = Budget { saver: true, heat: Heat::Hot, ..budget(choice) };
        assert!(!power.still(&heavy), "{choice} stopped the scene");
        let (quality, why) = power.level(Quality::Q0);
        let fixed = Quality::from_level(power.choice.fixed().unwrap());
        assert_eq!((quality, why), (fixed, Why::User), "{choice}");
        let (cost, most) = power.over(&heavy, quality).expect(choice);
        assert!(cost > most && most == Tier::T0.budget(), "{choice} {cost} {most}");
        assert_eq!(power.automatic(&heavy, quality), "stop", "{choice}");
    }
    let fixed = budget("q3");
    assert_eq!((fixed.still(&light), fixed.automatic(&light, Quality::Q3)), (false, ""));
    assert_eq!(budget("auto").automatic(&light, Quality::Q0), "");
}

#[test]
fn a_chosen_level_over_the_budget_says_automatic_would_lower_it_when_it_fits_lower() {
    let pond = runtime(4);
    let power = Budget { choice: QualityChoice::Fixed(3), ..Budget::new(Tier::T0, false, 60) };
    assert!(!power.heavy(&pond) && power.over(&pond, Quality::Q3).is_some());
    assert_eq!(power.automatic(&pond, Quality::Q3), "lower");
}
