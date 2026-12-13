use super::super::item::Rect;
use super::Painter;

const FAR_PIXELS: u64 = 16 << 20;
const FAR_EDGE: u32 = 8192;

type Fit = (Rect, [f32; 2], (u32, u32));

impl Painter<'_, '_, '_> {
    pub(crate) fn fit_layer(&self, i: usize, shown: Rect) -> Option<(Fit, Option<Rect>)> {
        let fit = |bounds: Rect| shown.pixels(bounds).map(|r| self.fitted(i, r));
        let room = self.room();
        let wide = self.level(i).map(|own| room.union(own.grow(-self.reach(i)))).filter(|wide| *wide != room);
        let whole = wide
            .and_then(fit)
            .filter(|(_, _, s)| u64::from(s.0) * u64::from(s.1) <= FAR_PIXELS && s.0.max(s.1) <= FAR_EDGE)
            .filter(|(r, dense, _)| {
                let (w, h) = r.size();
                let small = u64::from(w) * u64::from(h) <= FAR_PIXELS && w.max(h) <= FAR_EDGE;
                small || self.closes(i, *dense).is_none()
            });
        match whole {
            Some(found) => Some((found, wide)),
            None => fit(room).map(|found| (found, None)),
        }
    }
}
