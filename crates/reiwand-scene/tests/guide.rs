use reiwand_scene::{Guide, Measure, Memory, Quality, Remembered};
use std::time::{Duration, Instant};

const PERIOD: f32 = 1000.0 / 60.0;

fn feed(guide: &mut Guide, at: &mut Instant, ms: f32, seconds: u64, (level, rises): (Quality, bool)) {
    for _ in 0..seconds * 60 {
        *at += Duration::from_micros(16_667);
        guide.feed(*at, ms, PERIOD, (level, rises));
    }
}

#[test]
fn slow_frames_ask_for_a_lower_level_and_the_answer_stays_until_it_is_applied() {
    let (mut guide, mut at) = (Guide::default(), Instant::now());
    assert_eq!(guide.verdict(), Measure::Measuring);
    feed(&mut guide, &mut at, 10.0, 3, (Quality::Q3, true));
    assert_eq!(guide.verdict(), Measure::Fits);
    feed(&mut guide, &mut at, 15.0, 1, (Quality::Q3, true));
    assert_eq!(guide.verdict(), Measure::Fits, "one second over 85 % is not enough");
    feed(&mut guide, &mut at, 15.0, 2, (Quality::Q3, true));
    assert_eq!(guide.verdict(), Measure::Lower);
    feed(&mut guide, &mut at, 2.0, 30, (Quality::Q3, true));
    assert_eq!(guide.verdict(), Measure::Lower, "fast frames later do not take it back");
    assert_eq!(guide.timing().map(|(f, p)| (f.round(), p)), Some((2.0, PERIOD)));
}

#[test]
fn room_needs_six_seconds_under_half_and_power_that_rises() {
    let (mut guide, mut at) = (Guide::default(), Instant::now());
    feed(&mut guide, &mut at, 4.0, 5, (Quality::Q1, true));
    assert_eq!(guide.verdict(), Measure::Fits);
    feed(&mut guide, &mut at, 4.0, 2, (Quality::Q1, true));
    assert_eq!(guide.verdict(), Measure::Room);
    let mut battery = Guide::default();
    feed(&mut battery, &mut at, 4.0, 20, (Quality::Q1, false));
    assert_eq!(battery.verdict(), Measure::Fits, "no rise on battery, saver or heat");
    let mut top = Guide::default();
    feed(&mut top, &mut at, 1.0, 20, (Quality::Q3, true));
    assert_eq!(top.verdict(), Measure::Fits, "nothing above the highest level");
}

#[test]
fn slow_frames_at_the_lowest_level_are_told_and_change_nothing() {
    let (mut guide, mut at) = (Guide::default(), Instant::now());
    feed(&mut guide, &mut at, 10.0, 10, (Quality::Q0, true));
    assert_eq!(guide.verdict(), Measure::Fits);
    feed(&mut guide, &mut at, 40.0, 3, (Quality::Q0, true));
    assert_eq!((guide.verdict(), guide.verdict().name()), (Measure::Lowest, "lowest"));
    let kept = Remembered { level: Quality::Q0, ..Remembered::FIRST };
    assert_eq!(kept.settle(Quality::Q0, Measure::Lowest), kept);
}

#[test]
fn a_rise_that_chokes_again_becomes_the_ceiling() {
    let first = Remembered::FIRST;
    assert_eq!((first.level, first.ceiling, first.risen), (Quality::Q3, Quality::Q3, false));
    let lowered = first.settle(Quality::Q3, Measure::Lower);
    assert_eq!(lowered, Remembered { level: Quality::Q2, ceiling: Quality::Q3, risen: false });
    let again = lowered.settle(Quality::Q2, Measure::Lower);
    assert_eq!(again.level, Quality::Q1);
    let risen = again.settle(Quality::Q1, Measure::Room);
    assert_eq!(risen, Remembered { level: Quality::Q2, ceiling: Quality::Q3, risen: true });
    let choked = risen.settle(Quality::Q2, Measure::Lower);
    assert_eq!(choked, Remembered { level: Quality::Q1, ceiling: Quality::Q1, risen: false });
    assert_eq!(choked.settle(Quality::Q1, Measure::Room), choked, "it never rises above its ceiling");
    let held = risen.settle(Quality::Q2, Measure::Fits);
    assert_eq!(held, Remembered { risen: false, ..risen }, "a rise that held is no longer on trial");
    assert_eq!(held.settle(Quality::Q2, Measure::Lower).ceiling, Quality::Q3);
    let capped = Remembered { level: Quality::Q3, ..first }.settle(Quality::Q2, Measure::Room);
    assert_eq!(capped.level, Quality::Q3, "a level held down by the battery does not climb");
    assert_eq!(first.settle(Quality::Q3, Measure::Measuring), first);
}

#[test]
fn the_memory_keeps_a_level_per_card_and_scene_and_forgets_it_with_a_new_driver() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("quality.json");
    let (card, other) = (("Radeon", "mesa 25.1"), ("Intel", "mesa 25.1"));
    let low = Remembered { level: Quality::Q1, ceiling: Quality::Q2, risen: false };
    let mut memory = Memory::read(Some(&path));
    assert_eq!(memory.kept(card, "lake"), Remembered::FIRST);
    assert!(memory.keep(card, "lake", low));
    assert!(!memory.keep(card, "lake", low), "the same level is not written again");
    memory.save(&path).unwrap();
    let read = Memory::read(Some(&path));
    assert_eq!(read.kept(card, "lake"), low);
    assert_eq!(read.kept(card, "city"), Remembered::FIRST);
    assert_eq!(read.kept(other, "lake"), Remembered::FIRST, "each card has its own memory");
    assert_eq!(read.kept(("Radeon", "mesa 25.2"), "lake"), Remembered::FIRST);
    let mut updated = read.clone();
    updated.keep(("Radeon", "mesa 25.2"), "city", low);
    assert_eq!(updated.kept(card, "lake"), Remembered::FIRST, "a new driver forgets the old levels");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"format\": 3") && text.contains("\"level\": \"q1\""), "{text}");
    assert!(text.contains("\"risen\": false"), "{text}");
    std::fs::write(&path, text.replace("\"risen\": false", "\"risen\": false, \"pace\": 2")).unwrap();
    assert_eq!(Memory::read(Some(&path)), Memory::default(), "an unknown field is not half read");
}
