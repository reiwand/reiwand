use super::Measure;
use crate::Quality;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Remembered {
    pub level: Quality,
    pub ceiling: Quality,
    pub risen: bool,
}

impl Remembered {
    pub const FIRST: Remembered = Remembered { level: Quality::Q3, ceiling: Quality::Q3, risen: false };

    pub fn settle(self, shown: Quality, verdict: Measure) -> Remembered {
        match verdict {
            Measure::Lower => {
                let level = shown.lower().min(self.level);
                let ceiling = if self.risen { level } else { self.ceiling };
                Remembered { level, ceiling, risen: false }
            }
            Measure::Room if shown == self.level && self.level < self.ceiling => {
                Remembered { level: Quality::from_level(self.level as u8 + 1), risen: true, ..self }
            }
            Measure::Fits | Measure::Room => Remembered { risen: false, ..self },
            Measure::Measuring | Measure::Lowest => self,
        }
    }
}
