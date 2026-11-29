use gstreamer as gst;
use gstreamer::prelude::*;
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

pub(crate) const SETTLE: Duration = Duration::from_secs(3);
const PRIMED: Duration = Duration::from_millis(200);

const STUCK: Duration = Duration::from_secs(10);
pub const LONGEST_START: Duration = Duration::from_secs(STUCK.as_secs() + SETTLE.as_secs());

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
    if changed == Ok(gst::StateChangeSuccess::Async) && !settle(playbin, within) {
        tracing::warn!(?state, "the audio output did not reach its state within {within:?}");
    }
    if changed.is_ok() && matches!(state, gst::State::Playing | gst::State::Null) {
        mark(playbin, playbin.current_state() == gst::State::Playing);
    }
    changed
}

static ASKED: Mutex<Vec<(gst::glib::WeakRef<gst::Element>, u64)>> = Mutex::new(Vec::new());

pub(crate) fn asked(playbin: &gst::Element) -> u64 {
    let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
    asked.retain(|(p, _)| p.upgrade().is_some());
    match asked.iter_mut().find(|(p, _)| p.upgrade().as_ref() == Some(playbin)) {
        Some((_, n)) => *n,
        None => 0,
    }
}

pub(crate) fn ask(playbin: &gst::Element) {
    let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
    match asked.iter_mut().find(|(p, _)| p.upgrade().as_ref() == Some(playbin)) {
        Some((_, n)) => *n += 1,
        None => asked.push((playbin.downgrade(), 1)),
    }
}

struct Hush {
    was: bool,
    asked: u64,
}

fn hush(playbin: &gst::Element) -> Option<Hush> {
    playbin.find_property("mute")?;
    let (was, asked) = (playbin.property::<bool>("mute"), asked(playbin));
    playbin.set_property("mute", true);
    Some(Hush { was, asked })
}

fn restore(playbin: &gst::Element, hush: Option<Hush>) {
    if let Some(Hush { was, asked: before }) = hush
        && asked(playbin) == before
    {
        playbin.set_property("mute", was);
    }
}

fn pulsed(playbin: &gst::Element) -> bool {
    let pulse = |e: &gst::Element| e.factory().is_some_and(|f| f.name() == "pulsesink");
    let set = playbin
        .find_property("audio-sink")
        .and_then(|_| playbin.property::<Option<gst::Element>>("audio-sink"));
    let bin = playbin.downcast_ref::<gst::Bin>();
    let mut elements = bin.into_iter().flat_map(|b| b.iterate_recurse().into_iter().flatten());
    set.as_ref().is_some_and(pulse) || elements.any(|e| pulse(&e))
}

fn prime(playbin: &gst::Element, within: Duration) -> Option<Hush> {
    if playbin.current_state() != gst::State::Paused || played(playbin) || pulsed(playbin) {
        return None;
    }
    let muted = hush(playbin);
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
