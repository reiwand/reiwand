use super::{SceneSpec, SceneState};
use crate::compositor::Level;
use crate::compositor::power::Power;
use reiwand_core::QualityChoice;
use reiwand_scene::{Guide, Measure, Quality, Remembered, Why};
use std::time::Instant;

#[cfg(test)]
mod tests;

const THRESHOLDS: &str = "lower above 85 % of the interval for 2 s, still above twice it at q0 for 2 s, \
     higher below half of it for 6 s";

pub(super) struct Steer {
    guide: Guide,
    kept: Remembered,
    shown: (Quality, Why),
    stalled: bool,
}

impl Steer {
    pub(super) fn new(shown: (Quality, Why)) -> Steer {
        Steer { guide: Guide::default(), kept: Remembered::FIRST, shown, stalled: false }
    }
}

pub(super) fn owned(spec: &SceneSpec, power: Power) -> Power {
    let held = if power.lowest { QualityChoice::Fixed(0) } else { spec.quality.unwrap_or(power.choice) };
    Power { choice: held, on_battery: power.on_battery || spec.pack.battery, ..power }
}

pub(super) fn auto(spec: &SceneSpec, power: Power, kept: Quality) -> (Quality, Why) {
    let power = Power { choice: QualityChoice::Auto, ..owned(spec, power) };
    let (quality, why) = power.level(kept);
    (quality.min(spec.pack.cap.unwrap_or(Quality::Q3)), why)
}

impl SceneState {
    pub(super) fn own(&self, power: Power) -> Power {
        owned(&self.spec, power)
    }

    fn stalled(&self, power: Power) -> bool {
        power.choice.is_auto() && self.steer.stalled
    }

    pub(super) fn level(&mut self, power: Power) -> Quality {
        let power = self.own(power);
        self.restop(power);
        let (quality, why) = power.choose(self.steer.shown);
        if quality != self.quality {
            self.steer.guide = Guide::default();
        }
        self.why = why;
        self.over = power.over(&self.runtime, quality);
        let lowered = reiwand_scene::lowers(self.over.is_some(), self.steer.guide.timing());
        self.automatic = match power.automatic(&self.runtime, quality) {
            _ if self.stalled(power) => "still",
            "" | "lower" if !power.choice.is_auto() && lowered => "lower",
            "lower" => "",
            automatic => automatic,
        };
        quality
    }

    fn restop(&mut self, power: Power) {
        let still = self.spec.hold.is_some() || power.still(&self.runtime) || self.stalled(power);
        if std::mem::replace(&mut self.still, still) == still {
            return;
        }
        if still && self.spec.hold.is_none() {
            tracing::debug!("the scene is too heavy for this device and stays at its poster time");
            self.runtime.seek(f64::from(self.runtime.scene.clock.poster_time));
        }
        self.uses = self.needs(self.quality);
    }

    pub(super) fn judge(&mut self, (samples, gpu_ms): (u64, f64), power: Power, refresh: u32, now: Instant) {
        if std::mem::replace(&mut self.samples, samples) == samples || self.still || self.lights {
            return;
        }
        let power = self.own(power);
        let period = 1000.0 / power.fps(&self.runtime, self.quality, refresh).max(1) as f32;
        let top = auto(&self.spec, power, Quality::Q3).0;
        let rises = power.raises() && power.choice.is_auto() && self.quality < top;
        if self.steer.guide.feed(now, gpu_ms as f32, period, (self.quality, rises)) {
            let verdict = self.steer.guide.verdict().name();
            tracing::debug!(
                verdict,
                gpu_ms,
                period,
                "measured the scene; any change waits until it is unseen"
            );
        }
    }

    pub(in crate::compositor) fn scene_key(&self) -> String {
        match self.spec.pack.props.id.as_str() {
            "" => self.spec.pack.path.display().to_string(),
            id => id.to_owned(),
        }
    }

    pub(in crate::compositor) fn remember(&mut self, kept: Remembered, power: Power) {
        (self.steer.kept, self.steer.shown) = (kept, auto(&self.spec, power, kept.level));
    }

    pub(in crate::compositor) fn unseen(&mut self, power: Power) -> Option<Remembered> {
        let measured = std::mem::take(&mut self.steer.guide).verdict();
        let automatic = self.own(power).choice.is_auto();
        let kept =
            if automatic { self.steer.kept.settle(self.steer.shown.0, measured) } else { self.steer.kept };
        self.steer.stalled |= automatic && measured == Measure::Still;
        let shown = auto(&self.spec, power, kept.level);
        if shown.0 != self.steer.shown.0 || self.steer.stalled && measured == Measure::Still {
            let (from, to, ceiling) = (self.steer.shown.0, shown.0, kept.ceiling);
            let verdict = measured.name();
            tracing::info!(
                ?from,
                ?to,
                ?ceiling,
                verdict,
                thresholds = THRESHOLDS,
                "scene quality changed unseen"
            );
        }
        self.steer.shown = shown;
        (std::mem::replace(&mut self.steer.kept, kept) != kept).then_some(kept)
    }

    pub(in super::super) fn drawn_at(&self) -> Quality {
        self.quality
    }

    pub(in super::super) fn quality(&self) -> Level {
        let (cost, budget) = self.over.unwrap_or_default();
        let (quality, reason) = (["q0", "q1", "q2", "q3"][self.quality as usize], self.why.name());
        let ((frame_ms, period_ms), automatic) = (self.steer.guide.timing().unzip(), self.automatic);
        let verdict = self.steer.guide.verdict().name();
        Level { quality, reason, cost, budget, automatic, frame_ms, period_ms, verdict }
    }
}
