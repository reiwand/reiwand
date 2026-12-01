use crate::hint::Hinter;
use crate::hinted::hinted;
use crate::text::plan;
use ab_glyph::{Font, FontArc, point};
use image::{Rgba, RgbaImage};
use reiwand_scene::{Align, Layout};

pub fn raster(
    fonts: &[FontArc],
    text: &str,
    px: f32,
    align: Align,
    k: f32,
    layout: &Layout,
) -> Option<RgbaImage> {
    placed(fonts, text, px, align, k, layout).map(|(image, _)| image)
}

pub fn placed(
    fonts: &[FontArc],
    text: &str,
    px: f32,
    align: Align,
    k: f32,
    layout: &Layout,
) -> Option<(RgbaImage, [f32; 2])> {
    let plan = plan(fonts, text, px, k, layout)?;
    let scale = plan.set.scale;
    let [margin, bx, by] = plan.margin;
    if layout.hinted {
        return Some(hinted(fonts, &plan, align, &Hinter::new(fonts, scale), layout.boxed));
    }
    let mut image = RgbaImage::from_pixel(plan.width, plan.height, Rgba([255, 255, 255, 0]));
    let mut boxes = Vec::new();
    let mut put = |x: i32, y: i32, c: f32| {
        if x >= 0
            && y >= 0
            && let Some(p) = image.get_pixel_mut_checked(x as u32, y as u32)
        {
            p.0[3] = p.0[3].max((c.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
    };
    for (row, line) in plan.lines.iter().enumerate() {
        let shift = match align {
            Align::Left => 0.0,
            Align::Center => (plan.block - line.width) / 2.0,
            Align::Right => plan.block - line.width,
        };
        let baseline = margin + by + plan.ascent + row as f32 * plan.advance;
        for g in &line.glyphs {
            let x = margin + bx + shift + g.x;
            let glyph = g.id.with_scale_and_position(scale, point(x, baseline));
            let Some(outline) = fonts[g.font].outline_glyph(glyph) else { continue };
            let bounds = outline.px_bounds();
            boxes.push([bounds.min.x, bounds.min.y, bounds.max.x, bounds.max.y].map(|v| v as i32));
            outline
                .draw(|gx, gy, c| put(bounds.min.x as i32 + gx as i32, bounds.min.y as i32 + gy as i32, c));
        }
    }
    if layout.boxed {
        boxed(&mut image, &boxes);
    }
    Some((image, [0.0; 2]))
}

pub(crate) fn boxed(image: &mut RgbaImage, boxes: &[[i32; 4]]) {
    let mut inside = vec![false; image.len() / 4];
    let (w, h) = (image.width() as i32, image.height() as i32);
    for [x0, y0, x1, y1] in boxes {
        for y in (*y0).max(0)..(*y1).min(h) {
            for x in (*x0).max(0)..(*x1).min(w) {
                inside[(y * w + x) as usize] = true;
            }
        }
    }
    for (p, kept) in image.pixels_mut().zip(inside) {
        let level = if kept { 255 } else { 0 };
        p.0[..3].fill(level);
    }
}
