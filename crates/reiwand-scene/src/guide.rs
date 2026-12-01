use crate::Quality;
use serde::Serialize;
use std::time::{Duration, Instant};

mod memory;
mod remembered;
mod window;

pub use memory::{Card, Memory};
pub use remembered::Remembered;
pub use window::Window;

pub const DROP: f32 = 0.85;
pub const ROOM: f32 = 0.5;
pub const STALL: f32 = 2.0;
pub const LOWER: Duration = Duration::from_secs(2);
pub const RAISE: Duration = Duration::from_secs(6);
const BREAK: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Measure {
    #[default]
    Measuring,
    Fits,
    Lower,
    Room,
    Still,
}

impl Measure {
    pub fn name(self) -> &'static str {
        ["measuring", "fits", "lower", "room", "still"][self as usize]
    }
}

#[derive(Debug, Clone, Default)]
pub struct Guide {
    window: Window,
    last: Option<Instant>,
    over: Option<Instant>,
    under: Option<Instant>,
    verdict: Measure,
    frame: Option<f32>,
    period: Option<f32>,
}

impl Guide {
    pub fn feed(&mut self, at: Instant, ms: f32, period: f32, (level, rises): (Quality, bool)) -> bool {
        if self.last.is_none_or(|l| at.saturating_duration_since(l) > BREAK) {
            (self.over, self.under) = (None, None);
        }
        self.last = Some(at);
        if ms.is_finite() && ms >= 0.0 {
            self.window.push(ms);
        }
        let Some(mean) = self.window.mean() else { return false };
        (self.frame, self.period) = (Some(mean), Some(period));
        if matches!(self.verdict, Measure::Lower | Measure::Still) {
            return false;
        }
        let slow = mean > period * if level > Quality::Q0 { DROP } else { STALL };
        let light = rises && level < Quality::Q3 && mean < period * ROOM;
        let over = lasted(&mut self.over, slow, at, LOWER);
        let under = lasted(&mut self.under, light, at, RAISE);
        let verdict = match () {
            _ if over && level == Quality::Q0 => Measure::Still,
            _ if over => Measure::Lower,
            _ if under || (self.verdict == Measure::Room && !slow) => Measure::Room,
            _ => Measure::Fits,
        };
        std::mem::replace(&mut self.verdict, verdict) != verdict
    }

    pub fn verdict(&self) -> Measure {
        self.verdict
    }

    pub fn frame_ms(&self) -> Option<f32> {
        self.frame
    }

    pub fn timing(&self) -> Option<(f32, f32)> {
        self.frame.zip(self.period)
    }
}

pub fn lowers(over: bool, timing: Option<(f32, f32)>) -> bool {
    timing.map_or(over, |(frame, period)| frame > period * DROP)
}

fn lasted(mark: &mut Option<Instant>, on: bool, at: Instant, wait: Duration) -> bool {
    *mark = if on { Some(mark.unwrap_or(at)) } else { None };
    mark.is_some_and(|m| at.saturating_duration_since(m) >= wait)
}
