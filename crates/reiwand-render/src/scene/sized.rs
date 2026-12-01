use super::SceneView;
use crate::Renderer;
use reiwand_core::UvRect;
use reiwand_scene::Quality;

impl SceneView {
    pub fn inner(&self, r: &Renderer, size: (u32, u32), quality: Quality) -> (u32, u32) {
        let scale = quality.render_scale_for(self.magnify(size)) * r.render_scale(size) * self.shrink.0;
        let side = |v: u32| (v as f32 * scale).round().max(1.0) as u32;
        (side(size.0), side(size.1))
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
