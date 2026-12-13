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
    restore(&line, hush(&line));
    assert!(!line.property::<bool>("mute"), "the mute put on to close was not taken off");
    let closing = hush(&line);
    line.set_property("mute", false);
    ask(&line);
    restore(&line, closing);
    assert!(!line.property::<bool>("mute"), "an unmute during the close was overwritten");
    line.set_property("mute", false);
    let closing = hush(&line);
    line.set_property("mute", true);
    ask(&line);
    restore(&line, closing);
    assert!(line.property::<bool>("mute"), "a mute during the close was overwritten");
}

#[test]
fn an_output_through_pulseaudio_is_closed_as_it_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let Some(line) = tone(dir.path()) else { return skipped("no playbin or fakesink") };
    assert!(!pulsed(&line), "a fakesink was taken for PulseAudio");
    let Ok(pulse) = gst::ElementFactory::make("pulsesink").build() else { return skipped("no pulsesink") };
    line.set_property("audio-sink", pulse);
    assert!(pulsed(&line), "pulsesink mirrors the mute of its stream later, so the close must not mute it");
}

#[test]
fn an_output_that_never_reached_playing_is_not_taken_for_one_that_played() {
    let _alone = alone();
    if gst::init().is_err() {
        return skipped("no GStreamer");
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let slow = dir.path().join("slow");
    assert!(std::process::Command::new("mkfifo").arg(&slow).status().unwrap().success());
    let line = format!("filesrc location=\"{}\" ! fakesink", slow.display());
    let Ok(line) = gst::parse::launch(&line) else { return skipped("no filesrc or fakesink") };
    let (opened, writer) = mpsc::channel();
    std::thread::spawn(move || drop(opened.send(std::fs::OpenOptions::new().write(true).open(&slow))));
    let _ = change_within(&line, gst::State::Playing, Duration::from_millis(300));
    assert!(!played(&line), "an output still on its way to PLAYING was marked as played");
    drop(writer.recv());
    let _ = line.set_state(gst::State::Null);
}
