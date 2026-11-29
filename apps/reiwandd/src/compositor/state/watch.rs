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

pub(in crate::compositor) fn watch(
    beat: &Beat,
    limit: Duration,
    stuck: impl FnOnce(Duration, &'static str) + Send + 'static,
) -> std::io::Result<()> {
    let watched = Arc::downgrade(&beat.0);
    let spawned = std::thread::Builder::new().name("reiwand-render-watch".into()).spawn(move || {
        loop {
            std::thread::sleep(limit / LOOKS);
            let Some(beat) = watched.upgrade().map(Beat) else { return };
            if let Some((held, step)) = beat.stuck().filter(|(held, _)| *held >= limit) {
                return stuck(held, step);
            }
        }
    });
    spawned.map(drop)
}

#[cfg(test)]
mod tests;
