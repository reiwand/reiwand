use super::super::item::Rect;
use super::Painter;
use reiwand_scene::{Affine, Content, EffectPlane};

const LEAST: f32 = 0.125;
const LOOSE: f32 = 1.5;
const WHOLE: f32 = 0.995;
pub(crate) const FEWEST: f32 = 4.0;
const SHRUNK: f32 = 2.5;
const FAINT: f32 = 0.25;
const MOST: f32 = 4_194_304.0;
const MOST_EDGE: f32 = 7168.0;
const WITHIN: f32 = 1.0;
const NEAREST: f32 = 2.0;
const SHRINKS: f32 = 3.0;

type Read = Option<(Rect, f32)>;
type Kept = (f32, f32, Option<f32>, Option<(Rect, Rect)>, Read);

fn finely(rect: Rect, [x, y]: [f32; 2]) -> (Rect, [f32; 2], (u32, u32)) {
    let k = (MOST / (rect.w * x * rect.h * y).max(1.0)).sqrt().min(1.0);
    let side = |v: f32, d: f32| (d * k).min(MOST_EDGE / v);
    let (x, y) = (side(rect.w, x), side(rect.h, y));
    let grid = Rect { w: rect.w * x, h: rect.h * y, ..rect }.bucket();
    (Rect { w: grid.w / x, h: grid.h / y, ..grid }, [x, y], grid.size())
}

impl Painter<'_, '_, '_> {
    fn texels(&self, i: usize) -> Option<[f32; 2]> {
        let d = &self.frame.draws[i];
        if d.effects.is_empty()
            || self.backdrop.is_some()
            || self.lean(i).is_some()
            || (self.flat.get().is_some() && !self.own_plane(i))
        {
            return None;
        }
        match &d.content {
            Content::Image { .. } | Content::Video { .. } => self.natural(i),
            Content::Mesh { texture: Some(t), .. } => self.images.get(t.as_ref()).map(|image| image.1),
            Content::Text { layout, .. } if layout.hinted => self.geometry(i).map(|(size, _)| size),
            _ => None,
        }
    }

    fn hinted(&self, i: usize) -> bool {
        matches!(&self.frame.draws[i].content, Content::Text { layout, .. } if layout.hinted)
    }

    fn tight(&self, i: usize, rect: Rect, [sx, sy]: [f32; 2]) -> Rect {
        let Some(own) = self.extent(i) else { return rect };
        let (x0, y0) = (rect.x.max(own.x - 2.0 * sx), rect.y.max(own.y - 2.0 * sy));
        let (x1, y1) = (
            (rect.x + rect.w).min(own.x + own.w + 2.0 * sx),
            (rect.y + rect.h).min(own.y + own.h + 2.0 * sy),
        );
        if x1 > x0 && y1 > y0 { Rect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 } } else { rect }
    }

    fn textured(&self, i: usize) -> bool {
        match &self.frame.draws[i].content {
            Content::Image { .. } | Content::Video { .. } => true,
            Content::Text { layout, .. } => layout.hinted,
            _ => false,
        }
    }

    pub(crate) fn own_plane(&self, i: usize) -> bool {
        let d = &self.frame.draws[i];
        let flat = |l: reiwand_scene::Lean| l.0[6] == 0.0 && l.0[7] == 0.0 && l.0[8] == 1.0;
        let own = self.flat.get().is_some_and(|(l, _)| Some(l) == d.lean && flat(l));
        own && matches!(d.layer.effect_plane, Some(EffectPlane::Layer | EffectPlane::LayerSharp))
    }

    pub(crate) fn fitted(&self, i: usize, rect: Rect) -> (Rect, [f32; 2], (u32, u32)) {
        let plain = rect.bucket();
        let (Some([tw, th]), Some((size, _))) = (self.texels(i), self.geometry(i)) else {
            return (plain, [1.0; 2], plain.size());
        };
        let m = self.local(i, size).0;
        let shown = [m[0].hypot(m[1]), m[2].hypot(m[3])];
        let ratio = (tw / shown[0].max(1e-6)).max(th / shown[1].max(1e-6));
        let dense = ratio * self.frame.quality.density();
        let image = self.textured(i);
        let fine = ratio > SHRUNK && self.hinted(i) && shown[0].min(shown[1]) > FAINT;
        let picture = image && dense >= WHOLE && (ratio <= SHRUNK || fine);
        let full = self.frame.quality.density() >= 1.0;
        let larger = self.photo(i) && full && dense < WHOLE;
        if (dense >= WHOLE && !picture) || (picture && (dense - 1.0).abs() < 1e-4) {
            return (plain, [1.0; 2], plain.size());
        }
        let dense = if picture { dense } else { dense.max(LEAST) };
        let step = [shown[0] / tw, shown[1] / th];
        let even = picture || larger || (step[0] / step[1] - 1.0).abs() < 1e-3;
        let rect = if fine { self.tight(i, rect, step) } else { rect };
        let level = m[1].abs() < 1e-4 && m[2].abs() < 1e-4;
        let square = level && even;
        let own = square && full && tw.min(th) >= FEWEST && rect.w / step[0] * rect.h / step[1] <= MOST;
        if fine && !own {
            let each = step.map(|s| self.frame.quality.density() / s);
            return finely(rect, if level { each } else { [dense; 2] });
        }
        if !image || !square || !full || (picture && tw.min(th) < FEWEST) {
            let dense = if full && dense < 1.0 && !picture { (dense * LOOSE).min(1.0) } else { dense };
            let (w, h) = self.dense_at(plain.size(), dense);
            let least = |v: u32| if picture { v.max(FEWEST as u32) } else { v };
            return (plain, [dense; 2], (least(w), least(h)));
        }
        let [sx, sy] = if picture || larger { step } else { [step[0]; 2] };
        let x0 = m[4] + ((rect.x - m[4]) / sx).floor() * sx;
        let y0 = m[5] + ((rect.y - m[5]) / sy).floor() * sy;
        let n = |from: f32, to: f32, s: f32| ((to - from) / s - 1e-3).ceil().max(1.0);
        let (w, h) = (n(x0, rect.x + rect.w, sx), n(y0, rect.y + rect.h, sy));
        let grid = Rect { x: x0, y: y0, w, h }.bucket();
        let fit = Rect { w: grid.w * sx, h: grid.h * sy, ..grid };
        (fit, [1.0 / sx, 1.0 / sy], grid.size())
    }

    pub(crate) fn closes(&self, i: usize, [dense, high]: [f32; 2]) -> Option<f32> {
        let full = self.frame.quality.density() >= 1.0;
        let larger = self.photo(i) && full && dense.max(high) < 1.0 - 1e-4;
        ((dense.max(high) > 1.0 || larger) && !self.own_plane(i) && !self.hinted(i)).then_some(1.0)
    }

    pub(crate) fn read_as(&self, i: usize, [dense, high]: [f32; 2]) -> Read {
        let d = &self.frame.draws[i];
        if dense.max(high) >= 1.0 {
            return self.upright(i).map(|own| (own, SHRINKS));
        }
        let (size, _) = self.geometry(i)?;
        let m = self.local(i, size);
        let flat = m.0[1].abs() < 1e-4 && m.0[2].abs() < 1e-4;
        let bare = d.layer.margin.is_none() && self.reach(i) == 0.0;
        let own = Rect::around([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].map(|p| m.apply(p)))?;
        if self.blocky(i) { Some((own, NEAREST)) } else { (flat && bare).then_some((own, WITHIN)) }
    }

    pub(crate) fn sharp(&self, j: usize, m: Affine, (w, h): (u32, u32)) -> (u32, u32) {
        let texels = match &self.frame.draws[j].content {
            Content::Image { .. } => self.natural(j),
            Content::Mesh { texture: Some(t), .. } => self.images.get(t.as_ref()).map(|image| image.1),
            _ => None,
        };
        let (Some([tw, th]), Some((size, _))) = (texels, self.geometry(j)) else { return (w, h) };
        let (l, m) = (self.local(j, size).0, m.0);
        if l[1] != 0.0 || l[2] != 0.0 || m[1] != 0.0 || m[2] != 0.0 {
            return (w, h);
        }
        let q = self.frame.quality.density();
        let side = |t: f32, need: f32, shown: f32, n: u32| {
            ((t * (need / shown).abs() * q - 1e-3).ceil().max(1.0) as u32).min(n)
        };
        (side(tw, m[0], l[0], w), side(th, m[3], l[3], h))
    }

    pub(crate) fn closing<T>(&mut self, last: bool, draw: impl FnOnce(&mut Self) -> T) -> T {
        let Some(screen) = self.close.0.filter(|_| last && self.close.1) else { return draw(self) };
        let texels = if screen < 0.0 { (self.density, self.tall) } else { (screen, 1.0) };
        let texels =
            (std::mem::replace(&mut self.density, texels.0), std::mem::replace(&mut self.tall, texels.1));
        self.snap.1 = true;
        let done = draw(self);
        (self.density, self.tall, self.snap.1) = (texels.0, texels.1, false);
        done
    }

    pub(crate) fn snapped(&self, rect: Rect, dense: f32) -> Option<(Rect, Rect)> {
        let edge = |v: f32| (v - 0.5).ceil();
        let (x, y) = (edge(rect.x), edge(rect.y));
        let w = (edge(rect.x + rect.w) - x).max(1.0);
        let whole = Rect { x, y, w, h: (edge(rect.y + rect.h) - y).max(1.0) };
        (dense.max(1.0) > 1.0 && whole != rect).then_some((rect, whole))
    }

    pub(crate) fn dense(&self, size: (u32, u32)) -> (u32, u32) {
        let (w, _) = self.dense_at(size, self.density);
        (w, self.dense_at(size, self.density * self.tall).1)
    }

    pub(crate) fn swapped(&mut self, (d, t, c, s, o): Kept) -> Kept {
        use std::mem::replace;
        (
            replace(&mut self.density, d),
            replace(&mut self.tall, t),
            replace(&mut self.close.0, c),
            replace(&mut self.snap.0, s),
            replace(&mut self.own, o),
        )
    }

    pub(crate) fn across(&self, (w, h): (f32, f32), k: f32) -> (u32, u32) {
        let side = |v: f32, d: f32| (v * k * d - 1e-3).ceil().max(1.0) as u32;
        (side(w, self.density), side(h, self.density * self.tall))
    }

    fn dense_at(&self, (w, h): (u32, u32), dense: f32) -> (u32, u32) {
        let side = |v: u32| ((v as f32 * dense - 1e-3).ceil() as u32).max(1);
        (side(w), side(h))
    }
}
