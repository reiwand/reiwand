use crate::told::{fill, told, tr};

pub(super) fn fraction(text: &str) -> Result<f32, String> {
    let v: f32 = text.parse().map_err(|_| fill(told("%1 is not a number"), &[&text]))?;
    (0.0..=1.0).contains(&v).then_some(v).ok_or_else(|| tr(told("from 0 to 1")).to_owned())
}

pub(super) fn screen_size(text: &str) -> Result<(u32, u32), String> {
    let side = |v: &str| v.trim().parse::<u32>().ok().filter(|v| (16..=8192).contains(v));
    let (w, h) = text
        .split_once(['x', 'X'])
        .ok_or_else(|| tr(told("use WIDTHxHEIGHT, such as 1920x1080")).to_owned())?;
    side(w).zip(side(h)).ok_or_else(|| tr(told("each side from 16 to 8192")).to_owned())
}

fn point(text: &str) -> Result<[f32; 2], String> {
    let (x, y) = text.split_once(',').ok_or("use X,Y")?;
    let at = |v: &str| fraction(v.trim());
    Ok([at(x)?, at(y)?])
}

pub(super) fn pointer(text: &str) -> Result<([f32; 2], [f32; 2]), String> {
    let (from, to) = text.split_once(':').unwrap_or((text, text));
    Ok((point(from)?, point(to)?))
}
