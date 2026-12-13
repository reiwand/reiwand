use crate::hint::{Hinter, Shape};
use crate::text::Plan;
use ab_glyph::{Font, FontArc, GlyphId, point};
use image::{Rgba, RgbaImage};
use reiwand_scene::{Align, Layout, Valign};

const MAX_EDGE: i32 = 4096;

struct Mark {
    font: usize,
    id: GlyphId,
    pen: [i32; 2],
    shape: Option<Shape>,
    cbox: Option<[i32; 4]>,
}

fn marks(fonts: &[FontArc], plan: &Plan, align: Align, hinter: &Hinter, step: i32) -> Vec<Mark> {
    let mut marks = Vec::new();
    for (row, line) in plan.lines.iter().enumerate() {
        let shift = match align {
            Align::Left => 0.0,
            Align::Center => ((plan.block - line.width) / 2.0).floor(),
            Align::Right => (plan.block - line.width).floor(),
        };
        for g in &line.glyphs {
            let pen = [(shift + g.x).floor() as i32, row as i32 * step];
            let shape = hinter.shape(g.font, g.id);
            let cbox = match &shape {
                Some(s) => s.cbox(),
                None => {
                    let glyph = g.id.with_scale_and_position(plan.set.scale, point(0.0, 0.0));
                    fonts[g.font].outline_glyph(glyph).map(|o| {
                        let b = o.px_bounds();
                        [b.min.x.floor(), b.min.y.floor(), b.max.x.ceil(), b.max.y.ceil()].map(|v| v as i32)
                    })
                }
            };
            marks.push(Mark { font: g.font, id: g.id, pen, shape, cbox });
        }
    }
    marks
}

pub(crate) fn hinted(
    fonts: &[FontArc],
    plan: &Plan,
    align: Align,
    hinter: &Hinter,
    layout: &Layout,
) -> (RgbaImage, [f32; 2]) {
    let [step, rise, fall] = sizes(plan, layout);
    let rows = plan.lines.len().max(1) as i32 - 1;
    let marks = marks(fonts, plan, align, hinter, step);
    let (mut low, mut high) = ([0, -rise], [0, step - rise + rows * step]);
    for m in &marks {
        let Some([x0, y0, x1, y1]) = m.cbox else { continue };
        low = [low[0].min(m.pen[0] + x0), low[1].min(m.pen[1] + y0)];
        high = [high[0].max(m.pen[0] + x1), high[1].max(m.pen[1] + y1)];
    }
    let [margin, bx, by] = plan.margin;
    let (mx, my) = ((margin - 1.0 + bx).ceil() as i32, (margin - 1.0 + by).ceil() as i32);
    let (ox, top) = (mx - low[0], my - low[1]);
    let width = (2 * mx + high[0] - low[0]).clamp(1, MAX_EDGE);
    let height = (2 * my + high[1] - low[1]).clamp(1, MAX_EDGE);
    let shift = [0.0, baseline([rise, fall], layout, rows * step) + edge(low[1] - my, high[1] + my, layout)];
    let mut image = RgbaImage::from_pixel(width as u32, height as u32, Rgba([255, 255, 255, 0]));
    let mut put = |x: i32, y: i32, c: u8| {
        if x >= 0
            && y >= 0
            && let Some(p) = image.get_pixel_mut_checked(x as u32, y as u32)
        {
            p.0[3] = p.0[3].max(c);
        }
    };
    for m in &marks {
        let at = [ox + m.pen[0], top + m.pen[1]];
        if let Some(shape) = &m.shape {
            shape.fill(at, &mut put);
            continue;
        }
        let glyph = m.id.with_scale_and_position(plan.set.scale, point(at[0] as f32, at[1] as f32));
        let Some(outline) = fonts[m.font].outline_glyph(glyph) else { continue };
        let b = outline.px_bounds();
        outline.draw(|gx, gy, c| {
            put(
                b.min.x as i32 + gx as i32,
                b.min.y as i32 + gy as i32,
                (c.clamp(0.0, 1.0) * 255.0).round() as u8,
            )
        });
    }
    (image, shift)
}

#[cfg(test)]
#[path = "hinted_tests.rs"]
mod tests;

fn baseline([rise, fall]: [i32; 2], layout: &Layout, below: i32) -> f32 {
    match layout.valign {
        Valign::Top => rise as f32,
        Valign::Center => (rise - below) as f32 / 2.0,
        Valign::Bottom => (-fall - below) as f32,
    }
}

pub(crate) fn sizes(plan: &Plan, layout: &Layout) -> [i32; 3] {
    let font = &plan.set.fonts[0];
    let Some(scale) = crate::text::fixed(font, plan.set.scale) else {
        return [plan.advance.round(), plan.ascent.ceil(), (-plan.descent).ceil()].map(|v| v as i32);
    };
    let at = |units: f32| {
        let product = (units.abs() as i64 * scale + 0x8000) >> 16;
        if units < 0.0 { -product } else { product }
    };
    let (ascent, descent) = (font.ascent_unscaled(), font.descent_unscaled());
    let step = layout
        .line_height
        .map_or((at(ascent - descent + font.line_gap_unscaled()) + 32) >> 6, |_| plan.advance.round() as i64);
    [step, (at(ascent) + 63) >> 6, -(at(descent) >> 6)].map(|v| v as i32)
}

fn edge(top: i32, bottom: i32, layout: &Layout) -> f32 {
    let (top, bottom) = (top as f32 + layout.reach, bottom as f32 - layout.reach);
    top + layout.origin * (bottom - top)
}
