use crate::scene;
use reiwand_scene::*;
use serde_json::{Value as Json, json};
use std::sync::Arc;

fn runtime(extra: Json, lengths: &[(&str, f32)]) -> Runtime {
    let mut layer = json!({ "id": "s", "type": "sound", "sound": "a", "loop": false, "play_on": "beat" });
    extra.as_object().unwrap().iter().for_each(|(k, v)| layer[k] = v.clone());
    let mut rt = Runtime::new(Arc::new(scene(json!([layer]))), Values::new());
    rt.set_lengths(lengths.iter().map(|(id, s)| (id.to_string(), *s)).collect());
    rt
}

fn ask(rt: &mut Runtime, commands: &[SoundCommand]) -> (bool, f64) {
    let control = SoundControl { commands: commands.to_vec(), volume: None };
    rt.set_script(ScriptOutputs { sounds: [("s".to_string(), control)].into(), ..Default::default() });
    now(rt)
}

fn now(rt: &Runtime) -> (bool, f64) {
    let voice = rt.voices().0[0];
    (voice.play, (voice.at * 1e3).round() / 1e3)
}

fn after(rt: &mut Runtime, step: f64) -> (bool, f64) {
    rt.advance(step);
    now(rt)
}

const PLAY: SoundCommand = SoundCommand::Play;
const PAUSE: SoundCommand = SoundCommand::Pause;

#[test]
fn play_starts_a_sound_again_each_time_it_has_ended() {
    let mut rt = runtime(json!({}), &[("a", 1.0)]);
    for turn in 0..4 {
        assert_eq!(ask(&mut rt, &[PLAY, PLAY]), (true, 0.0), "turn {turn}");
        assert_eq!(ask(&mut rt, &[PLAY]), (true, 0.0), "a second call in turn {turn}");
        assert_eq!(after(&mut rt, 0.5), (true, 0.5));
        assert_eq!(ask(&mut rt, &[PLAY]), (true, 0.5), "a call while it sounds does nothing");
        assert!(!after(&mut rt, 1.5).0);
    }
}

#[test]
fn a_pause_keeps_the_place_only_before_the_end() {
    let mut rt = runtime(json!({}), &[("a", 1.0)]);
    ask(&mut rt, &[PLAY]);
    rt.advance(0.5);
    assert!(!ask(&mut rt, &[PAUSE]).0);
    rt.advance(3.0);
    assert_eq!(ask(&mut rt, &[PLAY]), (true, 0.5), "paused before its end");
    rt.advance(2.0);
    assert!(!ask(&mut rt, &[PAUSE]).0);
    rt.advance(2.0);
    assert_eq!(ask(&mut rt, &[PLAY]), (true, 0.0), "paused after its end");
}

#[test]
fn play_waits_for_the_end_of_the_whole_list() {
    let list = json!({ "sound": "", "sounds": ["a", "b"], "pause": [1, 1] });
    let mut rt = runtime(list, &[("a", 1.0), ("b", 1.0)]);
    ask(&mut rt, &[PLAY]);
    rt.advance(1.5);
    assert_eq!(ask(&mut rt, &[PLAY]), (true, 1.5), "the silence between two clips is not the end");
    rt.advance(2.0);
    assert_eq!(ask(&mut rt, &[PLAY]), (true, 0.0));
}

#[test]
fn play_goes_on_when_the_sound_repeats_or_its_length_is_not_known() {
    for (extra, lengths) in [(json!({ "loop": true }), &[("a", 1.0)][..]), (json!({}), &[])] {
        let mut rt = runtime(extra, lengths);
        ask(&mut rt, &[PLAY]);
        rt.advance(5.0);
        assert_eq!(ask(&mut rt, &[PLAY]), (true, 5.0), "{lengths:?}");
    }
}

#[test]
fn a_trigger_keeps_starting_a_sound_no_script_took_over() {
    let mut rt = runtime(json!({ "play_on": "start" }), &[("a", 1.0)]);
    assert_eq!(after(&mut rt, 0.5), (true, 0.5));
    assert_eq!(ask(&mut rt, &[PLAY]), (true, 0.5), "taken over while it sounds");
    assert!(!after(&mut rt, 1.0).0);
    assert_eq!(ask(&mut rt, &[PLAY]), (true, 0.0));
}

#[test]
fn what_plays_is_counted_when_it_is_asked_for_even_if_nobody_mixes_it() {
    let with = |extra: Json, lengths: &[(&str, f32)]| {
        let mut rt = runtime(extra, lengths);
        let control = SoundControl { commands: vec![PLAY], volume: None };
        rt.set_script(ScriptOutputs { sounds: [("s".to_string(), control)].into(), ..Default::default() });
        let first = rt.sounds_playing();
        rt.advance(0.5);
        let middle = rt.sounds_playing();
        rt.advance(0.6);
        [first, middle, rt.sounds_playing()].map(|ids| ids.len())
    };
    assert_eq!(with(json!({}), &[("a", 1.0)]), [1, 1, 0]);
    assert_eq!(with(json!({ "play": false }), &[("a", 1.0)]), [0, 0, 0], "the play of the layer counts");
    assert_eq!(with(json!({}), &[]), [0, 0, 0], "a sound that could not be read never plays");
}
