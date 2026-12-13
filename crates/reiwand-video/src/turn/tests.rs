use super::*;
use crate::bank::Bank;
use crate::bus::Pipe;
use crate::{Shared, Soundtrack};
use std::sync::{Arc, mpsc};
use std::time::Instant;

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn alone() -> std::sync::MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

fn skipped(why: &str) {
    assert!(std::env::var_os("REIWAND_REQUIRE_VIDEO").is_none(), "GStreamer required: {why}");
    eprintln!("skipped: {why} (set REIWAND_REQUIRE_VIDEO=1 to fail instead)");
}

fn stuck_for(hold: Duration) -> mpsc::Receiver<()> {
    let (taken, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let turn = Turn::take(STUCK);
        let _ = taken.send(());
        std::thread::sleep(hold);
        drop(turn);
        let _ = taken.send(());
    });
    rx.recv().expect("the stuck change started");
    rx
}

#[test]
fn a_stuck_audio_output_neither_blocks_the_caller_nor_the_changes_after_it() {
    let _alone = alone();
    if gst::init().is_err() {
        return skipped("no GStreamer");
    }
    let pipeline = gst::Pipeline::new().upcast::<gst::Element>();
    let stuck = stuck_for(Duration::from_millis(600));
    let start = Instant::now();
    let sound = Soundtrack::open(&Bank::new(Vec::new()), &[], &[], 0.0, |_| {});
    assert!(start.elapsed() < Duration::from_millis(300), "opening a sound waited for another output");
    let waited = Instant::now();
    assert!(change_within(&pipeline, gst::State::Ready, Duration::from_millis(100)).is_ok());
    assert!(waited.elapsed() >= Duration::from_millis(500), "a change ran beside the stuck one");
    assert!(change(&pipeline, gst::State::Null, true).is_ok(), "the outputs stayed blocked");
    drop(sound);
    let _ = stuck.recv();
}

#[test]
fn an_audio_output_that_starts_while_another_is_stuck_still_starts() {
    let _alone = alone();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let Some(line) = tone(dir.path()) else { return skipped("no playbin or fakesink") };
    let stuck = stuck_for(SETTLE + Duration::from_millis(500));
    let pipe = Pipe::start(line.clone(), (String::new(), Shared::default()), Arc::new(|_| {}), true);
    let pipe = pipe.expect("starting does not wait");
    assert!(reaches(&line, gst::State::Paused, SETTLE * 2), "it stayed in {:?}", line.current_state());
    drop(pipe);
    assert!(reaches(&line, gst::State::Null, SETTLE * 2));
    let _ = stuck.recv();
}

#[test]
fn an_audio_output_that_closes_while_another_is_stuck_still_reaches_null() {
    let _alone = alone();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let Some(line) = tone(dir.path()) else { return skipped("no playbin or fakesink") };
    let pipe = Pipe::start(line.clone(), (String::new(), Shared::default()), Arc::new(|_| {}), true);
    assert!(reaches(&line, gst::State::Paused, SETTLE * 2));
    let stuck = stuck_for(SETTLE + Duration::from_millis(500));
    drop(pipe);
    assert!(reaches(&line, gst::State::Null, SETTLE * 3), "it was left in {:?}", line.current_state());
    let _ = stuck.recv();
}

#[test]
fn a_turn_that_is_never_given_back_is_taken_back() {
    let _alone = alone();
    let (taken, rx) = mpsc::channel();
    std::thread::spawn(move || {
        std::mem::forget(Turn::take(STUCK));
        let _ = taken.send(());
    });
    rx.recv().expect("the stuck change started");
    std::thread::sleep(Duration::from_millis(60));
    let next = Turn::take(Duration::from_millis(50));
    drop(next);
    let free = Instant::now();
    drop(Turn::take(STUCK));
    assert!(free.elapsed() < Duration::from_millis(50), "the turn was not free after the taken-back one");
}

#[test]
fn a_slow_change_keeps_the_turn_until_it_returns() {
    let _alone = alone();
    let slow = SETTLE + Duration::from_millis(800);
    let released = std::sync::Arc::new(Mutex::new(None::<Instant>));
    let (taken, rx) = mpsc::channel();
    let mark = released.clone();
    std::thread::spawn(move || {
        let turn = Turn::take(STUCK);
        let _ = taken.send(());
        std::thread::sleep(slow);
        *mark.lock().unwrap() = Some(Instant::now());
        drop(turn);
    });
    rx.recv().expect("the slow change started");
    drop(Turn::take(STUCK));
    let started = Instant::now();
    let released = released.lock().unwrap().expect("the slow change gave the turn back");
    assert!(
        started >= released,
        "a second change started {:?} before the slow one returned",
        released - started
    );
}

fn plays_of(line: &gst::Element) -> Arc<std::sync::atomic::AtomicUsize> {
    let plays = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (seen, own) = (plays.clone(), line.clone().upcast::<gst::Object>());
    line.bus().expect("a pipeline has a bus").set_sync_handler(move |_, m| {
        if let gst::MessageView::StateChanged(s) = m.view()
            && m.src() == Some(&own)
            && s.current() == gst::State::Playing
        {
            seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        gst::BusSyncReply::Drop
    });
    plays
}

fn tone(dir: &std::path::Path) -> Option<gst::Element> {
    gst::init().ok()?;
    let (rate, frames) = (8000u32, 16000u32);
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + frames * 2).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend([16, 0, 0, 0, 1, 0, 1, 0]);
    wav.extend(rate.to_le_bytes());
    wav.extend((rate * 2).to_le_bytes());
    wav.extend([2, 0, 16, 0]);
    wav.extend(b"data");
    wav.extend((frames * 2).to_le_bytes());
    wav.resize(wav.len() + frames as usize * 2, 0);
    let file = dir.join("quiet.wav");
    std::fs::write(&file, wav).ok()?;
    let playbin = crate::make("playbin").ok()?;
    playbin.set_property("uri", format!("file://{}", file.display()));
    let sink = gst::ElementFactory::make("fakesink").property("sync", true).build().ok()?;
    playbin.set_property("audio-sink", sink);
    playbin.set_property_from_str("flags", "audio+soft-volume");
    Some(playbin)
}

fn reaches(line: &gst::Element, state: gst::State, within: Duration) -> bool {
    let at = |line: &gst::Element| match state {
        gst::State::Paused => line.current_state() >= gst::State::Paused,
        state => line.current_state() == state,
    };
    let ends = Instant::now() + within;
    while Instant::now() < ends && !at(line) {
        std::thread::sleep(Duration::from_millis(20));
    }
    at(line)
}

mod closing;
