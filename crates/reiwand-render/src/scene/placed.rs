use super::item::{Fx, Rect, channel, rows, scale_of};
use super::paint::Painter;
use super::pipes::{Mode, Shader};
use super::{Fill, Op, Src};
use reiwand_scene::{Affine, Descriptor, EffectDraw};

impl Painter<'_, '_, '_> {
    pub(crate) fn pass(
        &mut self,
        shader: Shader,
        rect: Rect,
        out: Option<Src>,
        scale: f32,
        tex: [Src; 7],
        fx: Fx,
    ) -> Src {
        let Some((target, slot)) = self.place(rect, out, scale, tex[0], fx) else { return tex[0] };
        let mut all = [Src::Clear; 11];
        all[..7].copy_from_slice(&tex);
        let (more, mode, load, vertices, tex) = (None, Mode::Replace, false, self.sides(slot), self.set(all));
        self.ops.push(Op::Effect(Fill {
            target,
            shader,
            slot,
            tex,
            more,
            mode,
            load,
            vertices,
            scissor: None,
        }));
        target
    }

    pub(crate) fn set(&mut self, tex: [Src; 11]) -> u32 {
        self.sets.push(tex);
        self.sets.len() as u32 - 1
    }

    pub(crate) fn bare(&mut self, entry: &'static str, rect: Rect, tex: [Src; 7], fx: Fx) -> Src {
        let lease = Some(&mut *self.lease);
        let plain = self.r.pipes().chain(&self.r.device, std::iter::empty::<&Descriptor>(), lease);
        self.pass(Shader::Fx(plain, entry), rect, None, 1.0, tex, fx)
    }

    pub(crate) fn place(
        &mut self,
        rect: Rect,
        out: Option<Src>,
        scale: f32,
        first: Src,
        fx: Fx,
    ) -> Option<(Src, u32)> {
        if let Some(turned) = out.is_none().then(|| self.through(rect, scale, first, fx)).flatten() {
            return Some(turned);
        }
        let snap = self.snap.0.filter(|(fit, _)| self.snap.1 && *fit == rect && scale == 1.0);
        let size = snap.map_or(self.across((rect.w, rect.h), scale), |(_, r)| r.size());
        let out = out.or_else(|| self.acquire(size))?;
        let mut fx = self.placed(rect, self.size_of(first), fx);
        if let Some((f, r)) = snap {
            fx.span = [(r.x - f.x) / f.w, (r.y - f.y) / f.h, r.w / f.w - 1.0, r.h / f.h - 1.0];
        }
        if let Some((quad, near)) = self.own.filter(|_| self.snap.1) {
            let at = |v: f32, from: f32, span: f32| (v - from) / span.max(1e-6);
            let edge = |q: Rect| {
                let (x1, y1) = (at(q.x + q.w, rect.x, rect.w), at(q.y + q.h, rect.y, rect.h));
                [at(q.x, rect.x, rect.w), at(q.y, rect.y, rect.h), x1, y1]
            };
            fx.view[1][3] = if near { 2.0 } else { f32::from(u8::from(quad.is_some())) };
            quad.into_iter().for_each(|q| fx.view[2] = edge(q));
        }
        if let Some((_, _, view)) = self.virt.filter(|v| v.0 == first) {
            fx.view = view;
        }
        Some((out, self.pool.push(&fx)))
    }

    pub(crate) fn placed(&self, rect: Rect, (w, h): (u32, u32), fx: Fx) -> Fx {
        let px = scale_of(self.screen) * w as f32 / rect.w.max(1.0);
        let f = if let Some(own) = self.wide.get() { own } else { self.room() };
        let (x0, y0) = (((f.x - rect.x) / rect.w).max(0.0), ((f.y - rect.y) / rect.h).max(0.0));
        let (x1, y1) = (((f.x + f.w - rect.x) / rect.w).min(1.0), ((f.y + f.h - rect.y) / rect.h).min(1.0));
        Fx {
            texel: [1.0 / w as f32, 1.0 / h as f32, w as f32, h as f32],
            info: [fx.info[0], fx.info[1], fx.info[2], px],
            area: [rect.x, rect.y, rect.w, rect.h],
            clip: [x0, y0, x1.max(x0), y1.max(y0)],
            ..fx
        }
    }

    pub(crate) fn room(&self) -> Rect {
        if self.backdrop.is_some() || self.shut {
            return self.full;
        }
        let corners = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].map(|p| self.stage.apply(p));
        Rect::around(corners).map_or(self.full, |c| c.union(self.full))
    }

    pub(crate) fn base(&mut self, e: &EffectDraw<'_>, layer_uv: Affine) -> (Fx, Src) {
        let mask = e.mask_texture.as_deref().and_then(|id| self.picture(id));
        let crop = mask.map_or([1.0; 2], |image| image.crop);
        let mask = mask.map_or(Src::White, |image| self.ext(image));
        let mut fx = uniforms(e, layer_uv);
        fx.mask_m0[..3].iter_mut().for_each(|v| *v *= crop[0]);
        fx.mask_m1[..3].iter_mut().for_each(|v| *v *= crop[1]);
        (fx, mask)
    }
}

pub(crate) fn uniforms(e: &EffectDraw<'_>, layer_uv: Affine) -> Fx {
    let (mut mask_m0, mask_m1) = rows(layer_uv);
    mask_m0[3] = 1.0 - e.mask_strength;
    let mut slots = [[0.0; 4]; reiwand_scene::FX_SLOTS];
    slots[..e.turned.len()].copy_from_slice(&e.turned);
    Fx {
        slots,
        texel: [0.0; 4],
        channel: e.mask.map_or([0.0, 0.0, 0.0, 1.0], |m| channel(m.channel)),
        mask_m0,
        mask_m1,
        info: [f32::from(u8::from(e.mask.is_some_and(|m| m.invert))), 0.0, 0.0, 0.0],
        area: [0.0; 4],
        clip: [0.0, 0.0, 1.0, 1.0],
        velocity: [e.velocity[0], e.velocity[1], 0.0, 0.0],
        crop: [[0.0; 4]; 2],
        view: [[0.0; 4]; 3],
        span: [0.0; 4],
    }
}
