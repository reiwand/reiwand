use super::*;

#[test]
fn an_audio_output_that_never_played_plays_before_it_closes() {
    let _alone = alone();
    if gst::init().is_err() {
        return skipped("no GStreamer");
    }
    let Ok(line) = gst::parse::launch("audiotestsrc is-live=false ! fakesink sync=true") else {
        return skipped("no audiotestsrc or fakesink");
    };
    let plays = plays_of(&line);
    assert!(change(&line, gst::State::Paused, true).is_ok());
    assert_eq!(line.current_state(), gst::State::Paused);
    assert!(change(&line, gst::State::Null, true).is_ok());
    let played = plays.load(std::sync::atomic::Ordering::Relaxed) > 0;
    assert!(played, "the output closed without playing, so its PipeWire pool never started");
}

#[test]
fn an_audio_output_closed_from_a_pause_is_not_left_muted() {
    let _alone = alone();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let Some(line) = tone(dir.path()) else { return skipped("no playbin or fakesink") };
    assert!(change(&line, gst::State::Paused, true).is_ok());
    assert!(change(&line, gst::State::Null, true).is_ok());
    assert!(!line.property::<bool>("mute"), "a rebuilt output would stay silent");
    line.set_property("mute", true);
    assert!(change(&line, gst::State::Paused, true).is_ok());
    assert!(change(&line, gst::State::Null, true).is_ok());
    assert!(line.property::<bool>("mute"), "a muted output came back unmuted");
}

#[test]
fn an_audio_output_that_played_closes_from_a_pause_without_playing_again() {
    let _alone = alone();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let Some(line) = tone(dir.path()) else { return skipped("no playbin or fakesink") };
    let plays = plays_of(&line);
    assert!(change(&line, gst::State::Playing, true).is_ok());
    assert!(change(&line, gst::State::Paused, true).is_ok());
    assert!(change(&line, gst::State::Null, true).is_ok());
    let plays = plays.load(std::sync::atomic::Ordering::Relaxed);
    assert_eq!(plays, 1, "a paused output that had played was played again, audibly, before closing");
}

#[test]
fn a_mute_the_user_changed_while_closing_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let Some(line) = tone(dir.path()) else { return skipped("no playbin or fakesink") };
    line.set_property("mute", true);
    restore(&line, Some(false));
    assert!(!line.property::<bool>("mute"), "the mute put on to close was not taken off");
    line.set_property("mute", false);
    restore(&line, Some(true));
    assert!(!line.property::<bool>("mute"), "an unmute during the close was overwritten");
}
