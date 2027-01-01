use super::super::Src;
use super::super::item::Rect;
use super::super::paint::Painter;
use reiwand_scene::{MAX_PROJECTIONS, Picture};
use std::hash::{DefaultHasher, Hash, Hasher};

impl Painter<'_, '_, '_> {
    fn drawn_at(&self, id: &str) -> Option<usize> {
        self.frame.draws.iter().position(|d| d.layer.id == id)
    }

    fn cropped_gobo(&mut self, id: &str, j: usize) -> Option<Src> {
        let (own, (src, held)) = (self.extent(j)?, self.shared(j)?);
        let (x, y) = (own.x.max(held.x), own.y.max(held.y));
        let (w, h) = ((own.x + own.w).min(held.x + held.w) - x, (own.y + own.h).min(held.y + held.h) - y);
        if w <= 0.0 || h <= 0.0 {
            return Some(src);
        }
        let texels = self.size_of(src);
        let side = |part: f32, whole: f32, texels: u32| (part / whole * texels as f32).ceil().max(1.0) as u32;
        let size = (side(w, held.w, texels.0), side(h, held.h, texels.1));
        if size == texels { Some(src) } else { self.drawn(id, Rect { x, y, w, h }.affine(), size) }
    }

    pub(crate) fn gobos(&mut self) -> [Src; MAX_PROJECTIONS] {
        if let Some(found) = self.pool.glow.gobos {
            return found;
        }
        let mut out = [Src::White; MAX_PROJECTIONS];
        let frame = self.frame;
        for (k, slot) in out.iter_mut().enumerate().take(self.pool.glow.pictures()) {
            let picture = frame.lamps.get(self.pool.glow.slots[k]).and_then(|l| l.picture.as_ref());
            let found = match picture {
                Some(Picture::Asset(id)) => self.picture(id).map(|g| self.ext(g)),
                Some(Picture::Layer(id)) => self.drawn_at(id).and_then(|j| self.cropped_gobo(id, j)),
                None => None,
            };
            *slot = found.unwrap_or(Src::White);
        }
        self.pool.glow.gobos = Some(out);
        out
    }

    pub(crate) fn watch_gobos(&mut self) {
        let (mut h, mut live) = (DefaultHasher::new(), false);
        let frame = self.frame;
        for k in 0..self.pool.glow.pictures() {
            match frame.lamps.get(self.pool.glow.slots[k]).and_then(|l| l.picture.as_ref()) {
                Some(Picture::Asset(id)) => {
                    live |= self.videos.iter().any(|(n, _)| n == id);
                    self.molds.get(id.as_ref()).iter().for_each(|m| m.generation.hash(&mut h));
                }
                Some(Picture::Layer(id)) => {
                    let Some(j) = self.drawn_at(id) else { continue };
                    let (key, moving) = self.upstream(j);
                    (live, _) = (live || moving, key.hash(&mut h));
                }
                None => {}
            }
        }
        (self.pool.glow.live, self.pool.glow.seen) = (live, h.finish());
    }
}
