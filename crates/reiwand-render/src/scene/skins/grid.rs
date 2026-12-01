use reiwand_scene::{Affine, Quality};

const EDGE: f64 = 1e-3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Grid {
    pub(crate) rect: [i32; 4],
    pub(crate) cover: [f32; 2],
    pub(crate) shift: [f32; 2],
}

pub(crate) struct Place {
    pub(crate) screen: Affine,
    pub(crate) world: Affine,
    pub(crate) origin: [f32; 2],
    pub(crate) size: [f32; 2],
    pub(crate) room: [f32; 2],
}

impl Place {
    pub(crate) fn grid(&self, quality: Quality, edge: u32) -> Option<Grid> {
        if super::size::shrunk(quality) {
            return None;
        }
        let [a, b, c, d, e, f] = self.screen.then(self.world).0.map(f64::from);
        let aligned = a > 0.0 && d > 0.0 && b.abs() <= 1e-4 * a && c.abs() <= 1e-4 * d;
        let [sx, sy] = self.size.map(f64::from);
        let [ox, oy] = self.origin.map(f64::from);
        let [mx, my] = self.room.map(f64::from);
        let (e, f) = (e - a * ox * sx, f - d * oy * sy);
        let span = |k: f64, at: f64, len: f64, room: f64| {
            let (lo, hi) = (k * -room * len + at, k * (1.0 + room) * len + at);
            let (first, last) = ((lo + EDGE).floor(), (hi - EDGE).ceil());
            (first, (last - first).max(1.0))
        };
        let ((x, w), (y, h)) = (span(a, e, sx, mx), span(d, f, sy, my));
        let fits = w.max(h) <= f64::from(edge) && x.abs().max(y.abs()) < 1e7;
        if !(aligned && fits) {
            return None;
        }
        let cover = [(w / a) as f32, (h / d) as f32];
        let shift =
            [((a * sx + 2.0 * (e - x)) / w - 1.0) as f32, (1.0 - (d * sy + 2.0 * (f - y)) / h) as f32];
        Some(Grid { rect: [x as i32, y as i32, w as i32, h as i32], cover, shift })
    }
}
