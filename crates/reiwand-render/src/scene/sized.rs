use super::SceneView;
use crate::Renderer;
use reiwand_core::{Fit, UvRect};
use reiwand_scene::Quality;

impl SceneView {
    pub fn inner(&self, r: &Renderer, size: (u32, u32), quality: Quality) -> (u32, u32) {
        let scale = quality.render_scale_for(self.magnify(size)) * r.render_scale(size) * self.shrink.0;
        let side = |v: u32| (v as f32 * scale).round().max(1.0) as u32;
        (side(size.0), side(size.1))
    }

    pub fn view(&self, size: (u32, u32)) -> [f32; 4] {
        if let Some(part) = self.span {
            return part;
        }
        let fit = match self.fit {
            Fit::Tile => Fit::Center,
            Fit::Span => Fit::Fill,
            fit => fit,
        };
        let uv = UvRect::compute(fit, (self.canvas[0], self.canvas[1]), size);
        let [cw, ch] = self.canvas.map(|v| v as f32);
        [uv.offset[0] * cw, uv.offset[1] * ch, uv.scale[0] * cw, uv.scale[1] * ch]
    }

    pub fn placed(&self, size: (u32, u32)) -> Option<(UvRect, (u32, u32))> {
        let [x, y, w, h] = self.view(size);
        let [cw, ch] = self.canvas.map(|v| v as f32);
        let [l, t, r, b] = [x.max(0.0), y.max(0.0), (x + w).min(cw), (y + h).min(ch)];
        let [px, py, pw, ph] = [(l - x) / w, (t - y) / h, (r - l) / w, (b - t) / h];
        if (pw >= 0.999 && ph >= 0.999) || pw <= 0.0 || ph <= 0.0 {
            return None;
        }
        let side = |v: u32, part: f32| (v as f32 * part).round().max(1.0) as u32;
        let uv = UvRect { offset: [-px / pw, -py / ph], scale: [1.0 / pw, 1.0 / ph], repeat: false };
        Some((uv, (side(size.0, pw), side(size.1, ph))))
    }

    pub fn backdrop(&self) -> [f32; 4] {
        self.backdrop
    }

    pub fn bars(backdrop: [f32; 4], over: [u8; 3]) -> [u8; 3] {
        let [r, g, b, a] = backdrop.map(|c| c.clamp(0.0, 1.0));
        let mix = |c: f32, o: u8| (c * 255.0 * a + f32::from(o) * (1.0 - a)).round() as u8;
        [mix(r, over[0]), mix(g, over[1]), mix(b, over[2])]
    }

    pub fn shrunk(&self) -> f32 {
        self.shrink.0
    }

    pub fn gpu_time(&self) -> (u64, f64) {
        (self.clock.samples, self.clock.gpu_ms)
    }

    pub fn gpu_span(&self) -> f64 {
        self.clock.span_ms
    }

    pub(super) fn pace(&mut self, r: &Renderer) {
        if std::mem::take(&mut self.clock.fresh) {
            self.shrink = crate::timeout::shrink(self.shrink, self.clock.gpu_ms, r.gpu_timeout());
        }
    }
}
