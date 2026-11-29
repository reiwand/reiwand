use gstreamer as gst;
use gstreamer::prelude::*;
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

pub(crate) const SETTLE: Duration = Duration::from_secs(3);

static BUSY: Mutex<bool> = Mutex::new(false);
static FREED: Condvar = Condvar::new();

struct Turn;

impl Turn {
    fn take(within: Duration) -> Option<Turn> {
        let busy = BUSY.lock().unwrap_or_else(PoisonError::into_inner);
        let waited = FREED.wait_timeout_while(busy, within, |busy| *busy);
        let (mut busy, _) = waited.unwrap_or_else(PoisonError::into_inner);
        (!*busy).then(|| {
            *busy = true;
            Turn
        })
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        *BUSY.lock().unwrap_or_else(PoisonError::into_inner) = false;
        FREED.notify_one();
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
    let Some(_turn) = Turn::take(within) else {
        tracing::warn!("another audio output is still changing its state after {within:?}, this one waits");
        return Err(gst::StateChangeError);
    };
    if !settle(playbin, within) {
        tracing::warn!("the audio output did not finish its last change within {within:?}");
    }
    let changed = playbin.set_state(state);
    if changed == Ok(gst::StateChangeSuccess::Async) && !settle(playbin, within) {
        tracing::warn!(?state, "the audio output did not reach its state within {within:?}");
    }
    changed
}

#[cfg(test)]
mod tests;
