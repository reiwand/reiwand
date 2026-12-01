use super::super::item::{Item, Rect, ndc};
use super::super::paint::{Painter, Target};
use super::super::pipes::Mode;
use super::super::{Op, Src};
use reiwand_scene::{EffectInput, Kind};

impl Painter<'_, '_, '_> {
    fn blended(&self, i: usize) -> bool {
        let d = &self.frame.draws[i];
        let input = match &d.layer.kind {
            Kind::Text(t) => t.effect_input,
            _ => None,
        };
        !d.effects.is_empty() && input == Some(EffectInput::Blended)
    }

    pub(crate) fn isolate_over(&mut self, i: usize, target: Target) -> Option<(Src, Rect)> {
        let rect = self.extent(i).and_then(|r| r.pixels(self.full)).map(Rect::bucket);
        let Some(back) = rect.filter(|_| self.blended(i)).and_then(|r| self.under(r, target)) else {
            return self.isolate(i);
        };
        let outer = self.behind.replace((back, rect?));
        let out = self.isolate(i);
        self.behind = outer;
        self.release(back);
        out
    }

    pub(crate) fn lay_behind(&mut self, src: Src, rect: Rect) {
        let Some((back, from)) = self.behind else { return };
        let uv = [(rect.x - from.x) / from.w, (rect.y - from.y) / from.h, rect.w / from.w, rect.h / from.h];
        let mut item =
            Item { quad: [0.0, 0.0, 1.0, 1.0], uv, color: [1.0, 1.0, 1.0, 0.0], ..Item::default() };
        (item.m0, item.m1) = ndc(rect, rect.affine());
        let slot = self.pool.push(&item);
        let tex = [back, Src::White, Src::Clear];
        self.ops.push(Op::Draw { target: src, entry: "fs_texture", mode: Mode::Replace, slot, tex });
    }

    pub(crate) fn covered(&self, i: usize, mode: Mode) -> Mode {
        match mode {
            Mode::Normal if self.behind.is_some() && self.blended(i) => Mode::Coverage,
            _ => mode,
        }
    }
}
