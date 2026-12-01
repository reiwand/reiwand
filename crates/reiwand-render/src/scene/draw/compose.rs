use super::super::item::{Item, Rect, invert, ndc, toned};
use super::super::map::Map;
use super::super::paint::{Painter, Target};
use super::super::pipes::{Mode, Shader};
use super::super::{Op, Src};
use reiwand_scene::{Blend, Content, EffectEdge, EffectOutput};

const INSET: f32 = 0.15;

impl Painter<'_, '_, '_> {
    pub(crate) fn composite(&mut self, i: usize, src: Src, rect: Rect, target: Target, atop: bool) {
        let frame = self.frame;
        let d = &frame.draws[i];
        let quad = self.map(i, rect.affine());
        let bounds = match quad {
            Map::Flat(_) => rect.pixels(target.rect),
            leaned => leaned.bounds([0.0, 0.0, 1.0, 1.0]).and_then(|r| r.pixels(target.rect)),
        };
        let Some(bounds) = bounds else { return };
        let group = matches!(d.content, Content::Group { .. });
        let color = if group { toned(d.tint, d.brightness, self.srgb, d.opacity) } else { [d.opacity; 4] };
        let mut item =
            Item { quad: self.trimmed(i, rect), uv: [0.0, 0.0, 1.0, 1.0], color, ..Item::default() };
        let entry = match (self.grows(src, rect), self.blocky(i)) {
            (true, true) => {
                item.shape = [1.0; 4];
                "fs_picture"
            }
            (true, false) => "fs_kept",
            _ => "fs_texture",
        };
        quad.place(&mut item, target.rect);
        self.last_draw(i, (src, rect), &mut item);
        let (m, size) = self
            .geometry(i)
            .map_or((rect.affine(), [rect.w, rect.h]), |(size, _)| (self.local(i, size), size));
        let m = self.map(i, m);
        let masked =
            self.mask(&mut item, (d.mask, d.mask_texture.as_deref(), d.mask_strength), m, size, target);
        let (mode, back) = self.blend(&mut item, (d.blend, d.space), bounds, target, atop);
        let slot = self.pool.push(&item);
        self.ops.push(Op::Draw { target: target.src, entry, mode, slot, tex: [src, masked, back] });
        self.release(masked);
        self.release(back);
    }

    fn grows(&self, src: Src, rect: Rect) -> bool {
        let (w, h) = self.size_of(src);
        (w as f32) < rect.w - 0.5 || (h as f32) < rect.h - 0.5
    }

    fn blocky(&self, i: usize) -> bool {
        let image = match &self.frame.draws[i].content {
            Content::Image { asset, .. } => self.moving(asset).is_none(),
            _ => false,
        };
        image && self.cell(i).1.is_some_and(|s| s.nearest)
    }

    fn trimmed(&self, i: usize, rect: Rect) -> [f32; 4] {
        let whole = [0.0, 0.0, 1.0, 1.0];
        if self.lean(i).is_some() {
            return whole;
        }
        let Some(own) = self.extent(i).and_then(|e| e.pixels(self.room())) else { return whole };
        let at = |v: f32, from: f32, span: f32| ((v - from) / span.max(1.0)).clamp(0.0, 1.0);
        [
            at(own.x, rect.x, rect.w),
            at(own.y, rect.y, rect.h),
            at(own.x + own.w, rect.x, rect.w),
            at(own.y + own.h, rect.y, rect.h),
        ]
    }

    fn added(&mut self, from: usize, out: Src, onto: Src) -> bool {
        let mut last = self.ops[from..].iter_mut().filter_map(|op| match op {
            Op::Effect(f) if f.target == out => Some(f),
            _ => None,
        });
        let Some(f) = last.next_back() else { return false };
        let Shader::Fx(key, "fs_bloom_mix") = f.shader else { return false };
        (f.target, f.shader, f.mode, f.load) = (onto, Shader::Fx(key, "fs_bloom_add"), Mode::Add, true);
        let set = f.tex as usize;
        self.sets[set][0] = Src::Clear;
        self.release(out);
        true
    }

    pub(crate) fn adjust(&mut self, i: usize, target: Target) {
        self.adjusted(i, target);
        self.strip(i, target);
    }

    fn adjusted(&mut self, i: usize, target: Target) {
        if let Some(how) = self.captures(i) {
            return self.capture(i, target, how);
        }
        let frame = self.frame;
        let d = &frame.draws[i];
        if d.effects.is_empty() || self.idle(i) {
            return;
        }
        let from = self.ops.len();
        let out = self.effects(i, target.src, target.rect, invert(self.stage).then(target.rect.affine()));
        if out == target.src || (d.opacity >= 1.0 && self.added(from, out, target.src)) {
            return;
        }
        let mut item = Item {
            quad: [0.0, 0.0, 1.0, 1.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            color: [d.opacity; 4],
            ..Item::default()
        };
        (item.m0, item.m1) = ndc(target.rect, target.rect.affine());
        let (mode, back) = match d.space.filter(|_| d.opacity < 1.0) {
            Some(space) => self.blend(&mut item, (Blend::Normal, Some(space)), target.rect, target, false),
            None if d.opacity >= 1.0 => (Mode::Replace, Src::Clear),
            None => (Mode::Normal, Src::Clear),
        };
        let slot = self.pool.push(&item);
        self.ops.push(Op::Draw {
            target: target.src,
            entry: "fs_texture",
            mode,
            slot,
            tex: [out, Src::White, back],
        });
        self.release(out);
        self.release(back);
    }

    fn last_draw(&self, i: usize, (src, rect): (Src, Rect), item: &mut Item) {
        let layer = self.frame.draws[i].layer;
        if layer.effect_output == Some(EffectOutput::Straight) {
            item.size[2] = 1.0;
        }
        if layer.effect_edge == Some(EffectEdge::Inset) {
            let (w, h) = self.size_of(src);
            let own = self.geometry(i).map(|(size, _)| self.local(i, size).0);
            let own = own.filter(|m| m[1] == 0.0 && m[2] == 0.0);
            let [x, y, sw, sh] = own.map_or([rect.x, rect.y, rect.w, rect.h], |m| [m[4], m[5], m[0], m[3]]);
            let (u, uk) = inset(x, sw, (rect.x, rect.w), w);
            let (v, vk) = inset(y, sh, (rect.y, rect.h), h);
            item.uv = [u, v, uk, vk];
        }
    }
}

pub(crate) fn inset(at: f32, shown: f32, (from, span): (f32, f32), texels: u32) -> (f32, f32) {
    let e = INSET * span / texels as f32;
    let k = (shown - 2.0 * e) / shown;
    ((at + e + (from - at) * k - from) / span, k)
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_inset_reads_a_little_inside_the_layer_box_not_the_target() {
        let (u, k) = super::inset(911.75, 96.5, (910.75, 128.0), 256);
        let read = |x: f32| (u + (x - 910.75) / 128.0 * k) * 256.0;
        assert!((read(911.75) - (2.0 + 0.15)).abs() < 1e-3);
        assert!((read(911.75 + 96.5) - (2.0 + 193.0 - 0.15)).abs() < 1e-3);
        let (u, k) = super::inset(10.0, 50.0, (10.0, 50.0), 50);
        assert!((u - 0.15 / 50.0).abs() < 1e-6 && (k - 49.7 / 50.0).abs() < 1e-6);
    }
}
