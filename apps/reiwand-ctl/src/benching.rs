use crate::told::{fill, told};
use anyhow::{Context, Result};
use reiwand_format::{Limits, open};
use reiwand_render::SceneAssets;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub(crate) struct Packaged(pub PathBuf, bool);

impl Packaged {
    pub(crate) fn of(path: &Path) -> Result<Packaged> {
        if !path.is_dir() {
            return Ok(Packaged(path.to_owned(), false));
        }
        let out = reiwand_core::scratch::dir()?.join(format!("reiwand-bench-{}.wpak", std::process::id()));
        reiwand_format::build(path, &out, &Limits::default())?;
        Ok(Packaged(out, true))
    }
}

impl Drop for Packaged {
    fn drop(&mut self) {
        if self.1 {
            let _ = std::fs::remove_file(&self.0);
        }
    }
}

pub(crate) fn load(path: &Path) -> Result<(reiwand_scene::Scene, reiwand_scene::Values, SceneAssets)> {
    let mut package =
        open(path, &Limits::default()).with_context(|| fill(told("cannot open %1"), &[&path.display()]))?;
    let scene = package.scene()?;
    let mut assets = SceneAssets::read(&scene, |path| package.read_file(path).map_err(|e| e.to_string()))
        .map_err(anyhow::Error::msg)?;
    let file = path.to_owned();
    assets.reloadable(&scene, move || {
        let mut package = open(&file, &Limits::default()).ok()?;
        Some(move |path: &str| package.read_file(path).map_err(|e| e.to_string()))
    });
    let values = reiwand_scene::effective(&package.manifest.properties, &[]);
    Ok((scene, values, assets))
}

pub(crate) fn ms_of(value: &serde_json::Value, unit: &str) -> String {
    let at = |key: &str| value[key].as_f64().unwrap_or(0.0);
    format!("{:.3} {unit} (p95 {:.3}, max {:.3})", at("mean"), at("p95"), at("max"))
}

pub(crate) fn passes(report: &serde_json::Value) -> String {
    let timed = &report["pass_ms"];
    let Some(passes) = timed["passes"].as_array() else { return String::new() };
    let (frames, total) = (timed["frames"].as_u64().unwrap_or(0), timed["total"].as_f64().unwrap_or(0.0));
    let head =
        format!("passes       {total:.3} ms a frame in passes, from GPU timestamps of {frames} frames\n");
    passes.iter().fold(head, |all, pass| {
        let (label, ms) = (pass[0].as_str().unwrap_or_default(), pass[1].as_f64().unwrap_or(0.0));
        all + &format!("  {ms:8.4} ms  {label}\n")
    })
}

pub fn steered(auto: &Value) -> String {
    let mut out = String::new();
    if let Some(levels) = auto["levels"].as_array() {
        let at = |l: &Value| {
            let why =
                l[2].as_str().filter(|m| *m != "measuring").map_or(String::new(), |m| format!(" ({m})"));
            format!("{}{why} at {:.1} s", l[1].as_str().unwrap_or(""), l[0].as_f64().unwrap_or(0.0))
        };
        out += &format!("auto         {}\n", levels.iter().map(at).collect::<Vec<_>>().join(", "));
    }
    if let Some(frame) = auto["frame_ms"].as_f64() {
        let period = auto["period_ms"].as_f64().unwrap_or(0.0);
        let verdict = auto["verdict"].as_str().unwrap_or("");
        out += &format!("measured     {frame:.2} ms a frame of {period:.2} ms, verdict {verdict}\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::steered;
    use serde_json::json;

    #[test]
    fn the_automatic_level_prints_each_change_applied_unseen_and_the_last_verdict() {
        let auto = json!({ "levels": [[0.0, "q3", "measuring"], [2.2, "q2", "lower"], [9.0, "q1", "lower"]],
            "frame_ms": 12.5, "period_ms": 16.67, "verdict": "fits" });
        let text = steered(&auto);
        assert!(
            text.contains("auto         q3 at 0.0 s, q2 (lower) at 2.2 s, q1 (lower) at 9.0 s"),
            "{text}"
        );
        assert!(text.contains("12.50 ms a frame of 16.67 ms, verdict fits"), "{text}");
    }
}
