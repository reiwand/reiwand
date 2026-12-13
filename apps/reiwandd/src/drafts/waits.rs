use super::DECODED;
use reiwand_render::Pixels;
use std::path::Path;
use std::sync::Arc;

type Moving = (Arc<Pixels>, Vec<f32>);

fn base((w, h): (u32, u32)) -> u64 {
    u64::from(w).saturating_mul(u64::from(h)).saturating_mul(4)
}

pub(super) fn moving(path: &Path, decoded: u64) -> image::ImageResult<Moving> {
    let (atlas, durations) = reiwand_render::animation(&std::fs::read(path)?)?;
    let (size, held) = (atlas.dimensions(), path.to_owned());
    let again = move || reiwand_render::animation(&std::fs::read(&held).ok()?).ok().map(|(atlas, _)| atlas);
    let fits = decoded.saturating_add(base(size)) <= DECODED;
    Ok((if fits { Pixels::new(atlas) } else { Pixels::deferred(size, again) }, durations))
}

pub(super) fn later(path: &Path, linear: bool, decoded: u64, edge: u32) -> Option<Arc<Pixels>> {
    let size = reiwand_render::image_size(path).ok()?;
    let limits = reiwand_render::picture_limits();
    let deep = limits.max_alloc.is_some_and(|most| base(size).saturating_mul(4) > most);
    let whole = reiwand_render::within(size, &limits) && !deep && reiwand_render::fitted(size, edge) == size;
    let held = path.to_owned();
    let again = move || crate::scenes::image(std::fs::read(&held).ok()?, linear).ok();
    (whole && decoded.saturating_add(base(size)) > DECODED).then(|| Pixels::deferred(size, again))
}

pub(super) fn count(image: &Pixels, (decoded, waiting): (&mut u64, &mut u64)) -> bool {
    if image.late() {
        *waiting = waiting.saturating_add(image.bytes());
        return true;
    }
    *decoded = decoded.saturating_add(base(image.size()));
    image.packed().is_some() || *decoded <= DECODED
}
