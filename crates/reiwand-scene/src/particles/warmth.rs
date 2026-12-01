use super::{Flock, MAX_PREWARM2, System};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FirstStep {
    AtStart,
    OneStepIn,
}

pub(super) fn own(systems: &[System], flock: &Flock) -> Vec<f32> {
    let mut warm: Vec<f32> = Vec::with_capacity(flock.parts.len());
    for part in &flock.parts {
        let mine = systems[part.system].prewarm.clamp(0.0, MAX_PREWARM2);
        let host = match part.host.and_then(|h| warm.get(h)) {
            Some(w) => *w,
            None => 0.0,
        };
        warm.push(mine.max(host));
    }
    warm
}
