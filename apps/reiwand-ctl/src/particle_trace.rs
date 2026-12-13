use crate::told::{fill, told};
use anyhow::{Context, Result};
use std::path::Path;

pub const HELP: &str = "Also write every step the particles walk, prewarm and shown, to this file as JSON lines: one line per live particle with its state after the step and how it is drawn";

pub fn traced<T>(file: Option<&Path>, run: impl FnOnce() -> Result<T>) -> Result<T> {
    let Some(file) = file else { return run() };
    let cannot = || fill(told("cannot write %1"), &[&file.display()]);
    let to = std::fs::File::create(file).with_context(cannot)?;
    reiwand_render::trace_particles(Some(Box::new(std::io::BufWriter::new(to))))?;
    let done = run();
    let written = reiwand_render::trace_particles(None).with_context(cannot);
    let done = done?;
    written?;
    Ok(done)
}
