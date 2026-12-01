use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

const LEAST: Duration = Duration::from_secs(60);
const LOOKS: u32 = 4;

#[derive(Clone, Copy)]
pub(in crate::compositor) enum Step {
    Commands,
    Players,
    Frames,
    Pages,
    Drawing,
    Sounds,
}

const STEPS: [&str; 6] = ["commands", "video players", "video frames", "pages", "drawing", "sounds"];

struct Inner {
    start: Instant,
    busy: AtomicU64,
    step: AtomicU8,
}

#[derive(Clone)]
pub(in crate::compositor) struct Beat(Arc<Inner>);

impl Beat {
    pub(in crate::compositor) fn new() -> Self {
        Self(Arc::new(Inner { start: Instant::now(), busy: AtomicU64::new(0), step: AtomicU8::new(0) }))
    }

    pub(in crate::compositor) fn busy(&self) {
        self.0.busy.store(self.0.start.elapsed().as_millis() as u64 + 1, Relaxed);
    }

    pub(in crate::compositor) fn idle(&self) {
        self.0.busy.store(0, Relaxed);
    }

    pub(in crate::compositor) fn at(&self, step: Step) {
        self.0.step.store(step as u8, Relaxed);
    }

    fn stuck(&self) -> Option<(Duration, &'static str)> {
        let since = self.0.busy.load(Relaxed).checked_sub(1)?;
        let held = self.0.start.elapsed().saturating_sub(Duration::from_millis(since));
        Some((held, STEPS[usize::from(self.0.step.load(Relaxed))]))
    }
}

pub(in crate::compositor) fn limit(gpu_timeout: Duration) -> Duration {
    (gpu_timeout * 4).max(LEAST)
}

pub(in crate::compositor) struct Limits {
    pub(in crate::compositor) all: Duration,
    pub(in crate::compositor) build: Duration,
}

pub(in crate::compositor) fn watch(
    beat: &Beat,
    limits: Limits,
    builds: impl Fn(Duration) -> Vec<u64> + Send + 'static,
    stuck: impl FnOnce(Duration, &'static str, Vec<u64>) + Send + 'static,
) -> std::io::Result<()> {
    let watched = Arc::downgrade(&beat.0);
    let spawned = std::thread::Builder::new().name("reiwand-render-watch".into()).spawn(move || {
        loop {
            std::thread::sleep(limits.all.min(limits.build) / LOOKS);
            let Some(beat) = watched.upgrade().map(Beat) else { return };
            let Some((held, step)) = beat.stuck() else { continue };
            let held_by = if held >= limits.build { builds(limits.build * 2) } else { Vec::new() };
            if held >= limits.all || !held_by.is_empty() {
                return stuck(held, step, held_by);
            }
        }
    });
    spawned.map(drop)
}

pub(in crate::compositor) fn stuck(held: Duration, step: &'static str, builds: Vec<u64>) {
    let held = held.as_secs();
    if builds.is_empty() {
        crate::fatal(&format!("the render thread has been stuck in {step} for {held} s"))
    }
    for _ in 0..reiwand_scene::STRIKES {
        if let Err(e) = reiwand_scene::strike(&builds) {
            tracing::warn!("cannot remember the package shaders that held the render thread: {e}");
        }
    }
    crate::fatal(&format!(
        "the render thread has been held for {held} s by a package shader build that never ended; its effect is left out from now on"
    ))
}

#[cfg(test)]
mod tests;
