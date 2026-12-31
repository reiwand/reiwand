use super::super::Src;
use super::super::item::{Fx, Rect, invert, rows};
use super::{Painter, Target};
use reiwand_scene::{Affine, EffectPlane, Lean, MaskMode};

impl Painter<'_, '_, '_> {
    fn sharpens(&self, i: usize) -> bool {
        let d = &self.frame.draws[i];
        let list = &self.frame.effects[d.effects.clone()];
        let Some(e) = list.last().filter(|_| d.layer.effect_plane == Some(EffectPlane::LayerSharp)) else {
            return false;
        };
        let plain = |f: &reiwand_scene::Descriptor| {
            f.passes.last().is_some_and(|p| p.vertex.is_none() && p.grid.is_none())
                && !(f.mask_mode == MaskMode::Mix && e.mask.is_some())
        };
        plain(e.descriptor) && e.descriptor.lite.as_deref().is_none_or(plain)
    }

    pub(crate) fn sides(&self, slot: u32) -> u32 {
        if self.flat.turn.get().1.is_some_and(|(_, s)| s == slot) { 6 } else { 3 }
    }

    pub(crate) fn shown_apart(&mut self, i: usize, target: Target, atop: bool) {
        let may = self.flat.get().is_none() && self.sharpens(i);
        self.flat.turn.set((may, None));
        if let Some((src, rect)) = self.isolate(i) {
            self.composite(i, src, rect, target, atop);
            self.release(src);
        }
        self.flat.turn.take();
    }

    pub(crate) fn through(&mut self, rect: Rect, scale: f32, first: Src, fx: Fx) -> Option<(Src, u32)> {
        let sharp = self.snap.1 && scale == 1.0 && self.close.0.is_some_and(|c| c < 0.0);
        let (lean, _) = self.flat.get().filter(|_| sharp && self.flat.turn.get().1.is_none())?;
        let l = Lean::of(self.screen).then(lean).then(Lean::of(invert(self.screen))).0;
        if l[6].abs() > 1e-6 || l[7].abs() > 1e-6 || (l[8] - 1.0).abs() > 1e-6 {
            return None;
        }
        let turn = Affine([l[0], l[3], l[1], l[4], l[2], l[5]]).then(rect.affine());
        let corners = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].map(|p| turn.apply(p));
        let bounds = Rect::around(corners)?.pixels(self.room())?;
        let out = self.acquire(bounds.size())?;
        let mut fx = self.placed(rect, self.size_of(first), fx);
        let (v0, v1) = rows(invert(bounds.affine()).then(turn));
        fx.view = [[v0[0], v0[1], v0[2], 3.0], [v1[0], v1[1], v1[2], 0.0], [0.0, 0.0, 1.0, 1.0]];
        let slot = self.pool.push(&fx);
        self.flat.turn.set((false, Some((bounds, slot))));
        Some((out, slot))
    }
}
