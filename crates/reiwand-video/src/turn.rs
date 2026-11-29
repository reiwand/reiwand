use gstreamer as gst;
use gstreamer::prelude::*;
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

pub(crate) const SETTLE: Duration = Duration::from_secs(3);
const PRIMED: Duration = Duration::from_millis(200);

const STUCK: Duration = Duration::from_secs(10);

type Holder = (u64, Instant, String);

static BUSY: Mutex<(u64, Option<Holder>)> = Mutex::new((0, None));
static FREED: Condvar = Condvar::new();
static PLAYED: Mutex<Vec<gst::glib::WeakRef<gst::Element>>> = Mutex::new(Vec::new());

fn mark(playbin: &gst::Element, playing: bool) {
    let mut played = PLAYED.lock().unwrap_or_else(PoisonError::into_inner);
    played.retain(|p| p.upgrade().is_some_and(|p| &p != playbin));
    playing.then(|| played.push(playbin.downgrade()));
}

fn played(playbin: &gst::Element) -> bool {
    let played = PLAYED.lock().unwrap_or_else(PoisonError::into_inner);
    played.iter().any(|p| p.upgrade().as_ref() == Some(playbin))
}

struct Turn(u64);

impl Turn {
    fn take(stuck: Duration) -> Turn {
        let mut busy = BUSY.lock().unwrap_or_else(PoisonError::into_inner);
        while let Some((_, since, who)) = busy.1.as_ref() {
            let age = since.elapsed();
            if age >= stuck {
                tracing::warn!(
                    thread = who,
                    "an audio output change never returned after {age:?}, the others go on"
                );
                break;
            }
            busy = FREED.wait_timeout(busy, stuck - age).unwrap_or_else(PoisonError::into_inner).0;
        }
        busy.0 += 1;
        let who = std::thread::current().name().unwrap_or("unnamed").to_string();
        busy.1 = Some((busy.0, Instant::now(), who));
        Turn(busy.0)
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        let mut busy = BUSY.lock().unwrap_or_else(PoisonError::into_inner);
        if busy.1.as_ref().is_some_and(|(id, ..)| *id == self.0) {
            busy.1 = None;
            FREED.notify_one();
        }
    }
}

fn settle(playbin: &gst::Element, within: Duration) -> bool {
    let (_, _, pending) = playbin.state(gst::ClockTime::from_nseconds(within.as_nanos() as u64));
    pending == gst::State::VoidPending
}

pub(crate) fn change(
    playbin: &gst::Element,
    state: gst::State,
    heard: bool,
) -> Result<gst::StateChangeSuccess, gst::StateChangeError> {
    if !heard {
        return playbin.set_state(state);
    }
    change_within(playbin, state, SETTLE)
}

pub(crate) fn change_within(
    playbin: &gst::Element,
    state: gst::State,
    within: Duration,
) -> Result<gst::StateChangeSuccess, gst::StateChangeError> {
    let _turn = Turn::take(STUCK);
    if !settle(playbin, within) {
        tracing::warn!("the audio output did not finish its last change within {within:?}");
    }
    let muted = (state == gst::State::Null).then(|| prime(playbin, within)).flatten();
    let changed = playbin.set_state(state);
    restore(playbin, muted);
    if changed.is_ok() && matches!(state, gst::State::Playing | gst::State::Null) {
        mark(playbin, state == gst::State::Playing);
    }
    if changed == Ok(gst::StateChangeSuccess::Async) && !settle(playbin, within) {
        tracing::warn!(?state, "the audio output did not reach its state within {within:?}");
    }
    changed
}

fn restore(playbin: &gst::Element, muted: Option<bool>) {
    if let Some(muted) = muted.filter(|_| playbin.property::<bool>("mute")) {
        playbin.set_property("mute", muted);
    }
}

fn prime(playbin: &gst::Element, within: Duration) -> Option<bool> {
    if playbin.current_state() != gst::State::Paused || played(playbin) {
        return None;
    }
    let muted = playbin.find_property("mute").map(|_| playbin.property::<bool>("mute"));
    muted.is_some().then(|| playbin.set_property("mute", true));
    let from = playbin.query_position::<gst::ClockTime>();
    if let Some(at) = from
        && playbin.seek_simple(gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE, at).is_ok()
    {
        settle(playbin, within);
    }
    if playbin.set_state(gst::State::Playing).is_err() || !settle(playbin, within) {
        tracing::warn!("the audio output could not play before it closes");
        return muted;
    }
    let ends = Instant::now() + PRIMED;
    while Instant::now() < ends && playbin.query_position::<gst::ClockTime>() == from {
        std::thread::sleep(Duration::from_millis(5));
    }
    muted
}

#[cfg(test)]
mod tests;
