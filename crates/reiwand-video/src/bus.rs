use crate::audio::{Audio, from_output};
use crate::wish::{Change, Gate, Wish};
use crate::{Error, Event, Shared, Sink, turn};
use gstreamer as gst;
use gstreamer::glib::WeakRef;
use gstreamer::prelude::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

const LOG_PERIOD: Duration = Duration::from_secs(5);
const STOP_WAIT: Duration = Duration::from_secs(2);
const STUCK: Duration = Duration::from_secs(1);

static STOPPING: AtomicUsize = AtomicUsize::new(0);

pub(crate) struct Pipe {
    pub(crate) playbin: gst::Element,
    wish: Arc<Wish>,
    stop: Arc<AtomicBool>,
    stopped: Option<Receiver<()>>,
}

impl Pipe {
    pub(crate) fn start(
        playbin: gst::Element,
        (uri, shared): (String, Shared),
        sink: Sink,
        audible: bool,
    ) -> Result<Pipe, Error> {
        let (stop, wish) = (Arc::new(AtomicBool::new(false)), Arc::new(Wish::new(true)));
        let bus = playbin.bus().expect("playbin has a bus");
        let (weak, flags) = (playbin.downgrade(), (stop.clone(), wish.clone()));
        let (done, stopped) = mpsc::channel::<()>();
        std::thread::Builder::new()
            .name("reiwand-video-bus".into())
            .spawn(move || {
                let _done = done;
                if begin(&weak, audible, &*sink) {
                    watch_bus(&bus, (&weak, uri, shared, audible), &flags.0, &flags.1, &*sink);
                }
            })
            .map_err(Error::state)?;
        Ok(Pipe { playbin, wish, stop, stopped: Some(stopped) })
    }

    pub(crate) fn set_playing(&self, playing: bool) {
        self.wish.set(playing);
        self.wake();
    }

    pub(crate) fn paused(&self) -> bool {
        self.wish.paused(&self.playbin)
    }

    fn wake(&self) {
        self.post("reiwand-wake");
    }

    pub(crate) fn post(&self, name: &str) {
        self.send(gst::Structure::new_empty(name));
    }

    pub(crate) fn send(&self, message: gst::Structure) {
        if let Some(bus) = self.playbin.bus() {
            bus.set_flushing(false);
            let _ = bus.post(gst::message::Application::new(message));
        }
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.wake();
        let (stopped, playbin) = (self.stopped.take(), self.playbin.clone());
        let reaper = std::thread::Builder::new().name("reiwand-video-reap".into()).spawn(move || {
            if let Some(stopped) = stopped
                && let Err(RecvTimeoutError::Timeout) = stopped.recv_timeout(STOP_WAIT)
            {
                let stuck = STOPPING.fetch_add(1, Ordering::Relaxed) + 1;
                tracing::warn!(stuck, "playback did not stop within {STOP_WAIT:?}, waiting for it");
                let _ = stopped.recv();
                STOPPING.fetch_sub(1, Ordering::Relaxed);
                tracing::info!("a playback that was slow to stop has stopped");
            }
            drop(playbin);
        });
        if let Err(e) = reaper {
            tracing::warn!("cannot wait for the playback to stop: {e}");
        }
    }
}

pub(crate) fn watch_bus(
    bus: &gst::Bus,
    (weak, uri, shared, audible): (&WeakRef<gst::Element>, String, Shared, bool),
    stop: &AtomicBool,
    wish: &Wish,
    sink: &dyn Fn(Event),
) {
    let mut gate = Gate::new(shared.seen.clone(), audible);
    let (mut warned, mut audio, mut pausing) = (None::<Instant>, Audio::new(uri, shared), None::<Instant>);
    while !stop.load(Ordering::Relaxed) {
        let (asked, wanted) = wish.read();
        if let Some(playbin) = weak.upgrade() {
            match (!audio.holding()).then(|| gate.apply(&playbin, (asked, wanted), wish)) {
                Some(Ok(Some(Change::Paused))) => pausing = Some(Instant::now() + STUCK),
                Some(Err(e)) if warned.is_none_or(|t| t.elapsed() >= LOG_PERIOD) => {
                    warned = Some(Instant::now());
                    tracing::warn!("cannot change the video state: {e}");
                }
                _ => {}
            }
            pausing = pausing.filter(|_| !wanted);
            if pausing.take_if(|at| *at <= Instant::now()).is_some() {
                unstick(&playbin, &mut audio);
            }
            audio.tick(&playbin, bus);
        }
        let wait = pausing.map(|at| gst::ClockTime::from_mseconds(remaining(at))).or(gate.wait(wanted));
        let Some(message) = bus.timed_pop(audio.wait().into_iter().chain(wait).min()) else { continue };
        let Some(playbin) = weak.upgrade() else { continue };
        match message.view() {
            gst::MessageView::Error(err) if err.src().is_some_and(from_output) => {
                audio.failed(&playbin, bus, err)
            }
            gst::MessageView::Error(err) => {
                tracing::debug!(details = err.debug().as_deref(), "video error");
                sink(Event::Error(err.error().to_string()));
                break;
            }
            gst::MessageView::AsyncDone(_) => audio.settled(&playbin),
            gst::MessageView::Application(a) => match a.structure() {
                Some(s) if s.name() == "reiwand-cut" => audio.retarget(&playbin),
                Some(s) if s.name() == "reiwand-seek" => {
                    let at = s.get::<u64>("at").map(gst::ClockTime::from_nseconds);
                    at.into_iter().for_each(|at| audio.goto(&playbin, at));
                }
                _ => {}
            },
            gst::MessageView::SegmentDone(_) => audio.again(&playbin, false),
            gst::MessageView::Eos(_) if !audio.cut.plain() => audio.again(&playbin, true),
            gst::MessageView::Eos(_) if audio.once() => {}
            gst::MessageView::Eos(_) => {
                let flags = gst::SeekFlags::FLUSH | gst::SeekFlags::KEY_UNIT;
                if let Err(e) = playbin.seek_simple(flags, gst::ClockTime::ZERO) {
                    tracing::debug!("cannot restart the video: {e}");
                }
            }
            _ => {}
        }
    }
    if let Some(playbin) = weak.upgrade() {
        let _ = turn::change(&playbin, gst::State::Null, audible);
    }
}

fn begin(weak: &WeakRef<gst::Element>, audible: bool, sink: &dyn Fn(Event)) -> bool {
    let Some(playbin) = weak.upgrade() else { return false };
    match turn::change(&playbin, gst::State::Paused, audible) {
        Err(e) if !audible => {
            sink(Event::Error(Error::state(e).to_string()));
            let _ = playbin.set_state(gst::State::Null);
            false
        }
        _ => true,
    }
}

fn unstick(playbin: &gst::Element, audio: &mut Audio) {
    let (_, current, pending) = playbin.state(gst::ClockTime::ZERO);
    let settled = pending == gst::State::VoidPending && current == gst::State::Paused;
    if let Some(at) = playbin.query_position().filter(|_| !settled) {
        tracing::debug!("the pause did not settle, finishing it at a key frame and then on the exact frame");
        audio.unstick(playbin, at);
    }
}

fn remaining(at: Instant) -> u64 {
    at.saturating_duration_since(Instant::now()).as_millis() as u64
}

#[cfg(test)]
mod tests;
