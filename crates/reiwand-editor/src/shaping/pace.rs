use crate::action::ClockSet;
use anyhow::{Result, ensure};
use reiwand_core::message::said;
use reiwand_core::settings::fps;
use serde_json::{Value, json};

pub(super) fn clock(c: &ClockSet) -> Result<Vec<(&'static str, Value)>> {
    let mut found = Vec::new();
    if let Some(step) = c.step {
        ensure!(
            (1.0..=3600.0).contains(&step),
            said(
                "editor.clock_step",
                "the values that follow the time of day change every 1 to 3600 seconds",
                &[]
            )
        );
        found.push(("step", json!((step * 1000.0).round() / 1000.0)));
    }
    if let Some(cap) = &c.max_fps {
        let rate = cap.as_u64().filter(|r| *r <= 240);
        ensure!(
            cap == fps::WORD || rate.is_some(),
            said("editor.clock_fps", "the frame cap is display or a whole number from 1 to 240", &[])
        );
        found.push((
            "max_fps",
            if rate.is_none_or(|r| r == u64::from(fps::DISPLAY)) { json!(fps::WORD) } else { cap.clone() },
        ));
    }
    Ok(found)
}

pub(super) fn heard(attack: Option<f64>, release: Option<f64>) -> Result<Vec<(&'static str, Value)>> {
    let ranges = [("attack", attack, 0.001, 2.0), ("release", release, 0.01, 10.0)];
    let mut found = Vec::new();
    for (key, value, low, high) in ranges {
        let Some(value) = value else { continue };
        ensure!(
            (low..=high).contains(&value),
            said(
                "editor.audio_range",
                "the %1 of the scene audio is from %2 to %3 seconds",
                &[&key, &low, &high]
            )
        );
        found.push((key, json!((value * 1000.0).round() / 1000.0)));
    }
    Ok(found)
}
