use super::super::item::Rect;
use super::Painter;
use reiwand_scene::EffectArea;

const FAR: [&str; 3] = ["scroll", "spin", "transform"];
const FAR_PIXELS: u64 = 16 << 20;
const FAR_EDGE: u32 = 8192;

type Fit = (Rect, [f32; 2], (u32, u32));

impl Painter<'_, '_, '_> {
    fn far(&self, i: usize) -> bool {
        let d = &self.frame.draws[i];
        let list = &self.frame.effects[d.effects.clone()];
        d.layer.effect_area == Some(EffectArea::Layer)
            || list.iter().any(|e| FAR.contains(&e.descriptor.id.as_str()))
    }

    pub(crate) fn fit_layer(&self, i: usize, shown: Rect) -> Option<(Fit, Option<Rect>)> {
        let fit = |bounds: Rect| shown.pixels(bounds).map(|r| self.fitted(i, r));
        let bounds = self.level(i).map(|own| self.room().union(own));
        let whole = self.far(i).then(|| bounds.and_then(fit)).flatten();
        let whole = whole
            .filter(|(_, _, s)| u64::from(s.0) * u64::from(s.1) <= FAR_PIXELS && s.0.max(s.1) <= FAR_EDGE);
        match whole {
            Some(found) => Some((found, bounds)),
            None => fit(self.room()).map(|found| (found, None)),
        }
    }
}
