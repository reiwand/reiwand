use super::super::item::Rect;
use super::{Painter, Target};
use reiwand_scene::Content;

const STEPS: f32 = 256.0;

pub(crate) struct Cut {
    pub(crate) pixels: [f32; 4],
    pub(crate) read: [f32; 4],
}

pub(crate) fn centre(v: f32) -> f32 {
    ((v * STEPS).round() / STEPS - 0.5).ceil()
}

impl Painter<'_, '_, '_> {
    pub(crate) fn photo(&self, i: usize) -> bool {
        matches!(self.frame.draws[i].content, Content::Image { .. } | Content::Video { .. })
    }

    pub(crate) fn upright(&self, i: usize) -> Option<Rect> {
        let d = &self.frame.draws[i];
        let bare = d.layer.margin.is_none() && self.reach(i) == 0.0;
        if !self.photo(i) || d.effects.is_empty() || d.lean.is_some() || !bare {
            return None;
        }
        let m = self.local(i, self.geometry(i)?.0);
        let flat = m.0[1].abs() < 1e-4 && m.0[2].abs() < 1e-4;
        Rect::around([[0.0, 0.0], [1.0, 1.0]].map(|p| m.apply(p))).filter(|_| flat)
    }

    pub(crate) fn cut_out(&self, i: usize, rect: Rect, size: (u32, u32), target: Target) -> Option<Cut> {
        let own = self.upright(i)?;
        let (drawn, all, same) = (own.pixels(self.room())?, target.rect, size == rect.size());
        let (tw, th) = self.size_of(target.src);
        let x = side((own.x, own.w), (drawn.x, drawn.w), (rect.x, rect.w), (all.x, all.w), (size.0, tw));
        let y = side((own.y, own.h), (drawn.y, drawn.h), (rect.y, rect.h), (all.y, all.h), (size.1, th));
        let needed = x.cut || y.cut || (!same && (x.loose || y.loose));
        needed.then_some(Cut {
            pixels: [x.pixels[0], y.pixels[0], x.pixels[1], y.pixels[1]],
            read: [x.read[0], y.read[0], x.read[1], y.read[1]],
        })
    }
}

struct Side {
    pixels: [f32; 2],
    read: [f32; 2],
    cut: bool,
    loose: bool,
}

type Span = (f32, f32);

fn side((from, span): Span, drawn: Span, rect: Span, target: Span, (texels, wide): (u32, u32)) -> Side {
    let (start, end, n) = (drawn.0, drawn.0 + drawn.1, texels as f32);
    let (a, b) = (centre(from).max(start), centre(from + span).min(end));
    let (low, high) = (target.0, target.0 + target.1);
    let texel = |v: f32| (v - rect.0) / rect.1.max(1.0) * n;
    let first = centre(texel(from)).clamp(0.0, n - 1.0);
    let last = centre(texel(from + span)).clamp(first + 1.0, n);
    let k = wide as f32 / target.1.max(1.0);
    Side {
        pixels: [(a - low) * k, (b - low) * k],
        read: [first / n, last / n],
        cut: a.max(low) != start.max(low) || b.min(high) != end.min(high),
        loose: (texel(start) - first).abs() > 1e-2 || (texel(end) - last).abs() > 1e-2,
    }
}

#[cfg(test)]
mod tests {
    use super::centre;

    #[test]
    fn a_side_starts_at_the_first_pixel_whose_centre_is_past_it_and_a_hair_of_error_moves_nothing() {
        assert_eq!([1918.44, 1918.6, 1918.0].map(centre), [1918.0, 1919.0, 1918.0]);
        assert_eq!([909.5, 909.5006, 909.4994, 909.51].map(centre), [909.0, 909.0, 909.0, 910.0]);
    }
}
