use crate::told::{fill, told, tr};
use reiwand_core::model::{Input, InputsReply, OutputState, State};
use std::collections::BTreeMap;

const SHOWN_ERRORS: usize = 5;

pub fn page_notes(o: &OutputState) -> Vec<String> {
    let first = o.page_errors.len().saturating_sub(SHOWN_ERRORS);
    let line = |l: &String| fill(told("the page reported an error and may not be drawing: %1"), &[l]);
    let errors = o.page_errors[first..].iter().map(line);
    let still = o.still.map(|s| reiwand_depth::still_note(&reiwand_depth::Places::default(), s).local());
    errors.chain(still).collect()
}

pub fn note(o: &OutputState) -> Option<String> {
    let over = o.quality_budget > 0.0 && o.quality_cost > o.quality_budget;
    let cost = |text: &str| {
        fill(text, &[&format!("{:.1}", o.quality_cost), &o.quality, &format!("{:.0}", o.quality_budget)])
    };
    let note = match (o.quality_auto.as_str(), o.quality_timing.quality_frame_ms) {
        ("lower", Some(ms)) => fill(
            told(
                "its frames take %1 ms on the graphics card at %2, more than the %3 ms a frame has at %4 frames a second: frames drop and battery use rises; automatic quality would lower it",
            ),
            &[
                &format!("{:.1}", ms),
                &o.quality,
                &format!("{:.1}", o.quality_timing.quality_period_ms.unwrap_or_default()),
                &o.quality_timing
                    .quality_period_ms
                    .filter(|p| *p > 0.0)
                    .map_or(0, |p| (1000.0 / p).round() as u32),
            ],
        ),
        ("heavy", _) if !over => tr(TRIANGLES),
        ("heavy", _) => cost(told(
            "this scene costs %1 units a frame at %2, more than the %3 this device is estimated to hold, and it stays heavy at the lowest level: frames may drop and battery use rise at every level",
        )),
        ("lower", _) => cost(told(
            "this scene costs %1 units a frame at %2, more than the %3 this device is estimated to hold: frames may drop and battery use rise; automatic quality would lower it",
        )),
        _ => return None,
    };
    let left =
        o.left_out.iter().filter(|l| l.starts_with("the effect ") && l.contains(" was left out: ")).count();
    Some(match left {
        0 => note,
        _ => fill(
            told("%1; %2 %3 out at every level to protect the graphics card"),
            &[&note, &left, &WORDS[usize::from(left > 1)]],
        ),
    })
}

pub fn measured(o: &OutputState) -> String {
    let t = &o.quality_timing;
    match (t.quality_frame_ms, t.quality_period_ms) {
        _ if t.quality_verdict.is_empty() => String::new(),
        (Some(ms), Some(period)) => format!("{ms:.1} of {period:.1} ms, {}", t.quality_verdict),
        _ => fill(told("not yet, %1"), &[&t.quality_verdict]),
    }
}

pub fn sandbox_note(o: &OutputState) -> Option<String> {
    (o.sandbox == "reduced")
        .then(|| tr(told("its web engine runs without part of its sandbox on this computer")))
}
pub fn sandbox_lines(outputs: &BTreeMap<String, OutputState>, ours: impl Fn(&String) -> bool) -> Vec<String> {
    let reduced = outputs.iter().filter(|(name, _)| ours(name));
    reduced.filter_map(|(name, o)| Some(format!("{name}: {}", sandbox_note(o)?))).collect()
}

const TRIANGLES: &str = told(
    "this scene draws more model triangles than this device holds: frames may drop and battery use rise at every level",
);
const WORDS: [&str; 2] = ["effect stays", "effects stay"];

pub(super) fn off(used: &reiwand_core::model::SceneInputs) -> Vec<&'static str> {
    let simple = [
        (used.audio, Input::Audio),
        (used.pointer, Input::Pointer),
        (used.clicks, Input::Clicks),
        (used.network, Input::Network),
        (used.rgb, Input::Rgb),
        (used.media, Input::Media),
    ];
    let combo = [
        (used.media && used.network, Input::MediaNetwork),
        (used.audio && used.network, Input::AudioNetwork),
    ];
    simple
        .into_iter()
        .chain(combo)
        .filter(|(on, i)| *on && !used.granted.contains(i))
        .map(|(_, i)| i.as_str())
        .collect()
}

pub fn notes(state: &str, inputs: &str) {
    let Ok(state) = serde_json::from_str::<State>(state) else {
        return;
    };
    state.outputs.iter().for_each(|(name, o)| {
        let words = crate::stillness::note(o).into_iter().chain(note(o));
        words.for_each(|n| eprintln!("{name}: {n}"));
        let more = sandbox_note(o).into_iter().chain(o.error.clone());
        let more = more.chain(page_notes(o));
        more.for_each(|n| eprintln!("{name}: {n}"));
    });
    let Ok(inputs) = serde_json::from_str::<InputsReply>(inputs) else {
        return;
    };
    inputs.shown.iter().for_each(|(name, used)| {
        let off = off(used);
        if !off.is_empty() {
            eprintln!(
                "{}",
                fill(
                    told("%1: %2 wants %3 but it is not granted here, so that part of the scene is off"),
                    &[&name, &used.scene, &off.join(", ")]
                )
            );
        }
    });
}
