use reiwand_scene::{Budget, Heat, Quality, Tier, Why};

#[test]
fn the_level_is_the_remembered_one_under_the_power_ceiling() {
    let mains = Budget::new(Tier::T0, false, 60);
    assert_eq!(mains.level(Quality::Q3), (Quality::Q3, Why::Full), "every card starts at the highest");
    assert_eq!(mains.level(Quality::Q1), (Quality::Q1, Why::Slow));
    assert_eq!(Budget::new(Tier::T3, true, 60).level(Quality::Q3), (Quality::Q2, Why::Battery));
    assert_eq!(Budget { saver: true, ..mains }.level(Quality::Q3), (Quality::Q1, Why::Saver));
    assert_eq!(Budget { saver: true, ..mains }.level(Quality::Q0), (Quality::Q0, Why::Slow));
    assert_eq!(Budget { heat: Heat::Warm, ..mains }.level(Quality::Q3), (Quality::Q2, Why::Heat));
    assert_eq!(Budget { heat: Heat::Hot, ..mains }.level(Quality::Q3), (Quality::Q0, Why::Heat));
    assert!(mains.raises() && !Budget::new(Tier::T3, true, 60).raises());
}
