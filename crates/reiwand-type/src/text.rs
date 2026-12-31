use ab_glyph::{Font, FontArc, GlyphId, PxScale, ScaleFont};
use reiwand_scene::Layout;

const MAX_EDGE: u32 = 4096;
const ELLIPSIS: char = '…';

#[derive(Debug, Clone, Copy)]
pub(crate) struct Placed {
    pub(crate) font: usize,
    pub(crate) id: GlyphId,
    pub(crate) x: f32,
}

#[derive(Debug, Default)]
pub(crate) struct Line {
    pub(crate) width: f32,
    pub(crate) glyphs: Vec<Placed>,
}

pub(crate) struct Typesetter<'f> {
    pub(crate) fonts: &'f [FontArc],
    pub(crate) scale: PxScale,
    spacing: f32,
    whole: Option<f32>,
    fixed: bool,
}

fn breaks_after(c: char) -> bool {
    let wide = matches!(u32::from(c), 0x2E80..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF);
    c.is_whitespace() || c == '-' || wide || u32::from(c) >= 0x20000
}

impl Typesetter<'_> {
    fn pick(&self, c: char) -> (usize, GlyphId) {
        let found = self.fonts.iter().enumerate().map(|(i, f)| (i, f.glyph_id(c))).find(|(_, id)| id.0 != 0);
        found.unwrap_or((0, self.fonts[0].glyph_id(c)))
    }

    fn cut(&self, v: f32, cut: fn(f32) -> f32) -> f32 {
        self.whole.map_or(v, |k| cut(v / k) * k)
    }

    fn width(&self, font: usize, id: GlyphId) -> f32 {
        let f = &self.fonts[font];
        match self.fixed.then(|| ppem(f, self.scale).zip(f.units_per_em())).flatten() {
            Some((per_em, upem)) => {
                let (units, per_em) = (f.h_advance_unscaled(id) as i64, (per_em * 64.0) as i64);
                (units * per_em).div_euclid(upem as i64 * 64) as f32
            }
            None => self.cut(f.as_scaled(self.scale).h_advance(id), f32::floor),
        }
    }

    fn advance(&self, (font, id): (usize, GlyphId)) -> f32 {
        self.width(font, id) + self.spacing
    }

    fn line(&self, chars: &[char]) -> Line {
        let (mut line, mut pen, mut last) = (Line::default(), 0.0, None::<(usize, GlyphId)>);
        for c in chars {
            let (font, id) = self.pick(*c);
            let scaled = self.fonts[font].as_scaled(self.scale);
            pen += last.filter(|l| l.0 == font).map_or(0.0, |l| self.cut(scaled.kern(l.1, id), f32::trunc));
            line.glyphs.push(Placed { font, id, x: pen });
            pen += self.width(font, id);
            if !c.is_whitespace() {
                line.width = pen;
            }
            pen += self.spacing;
            last = Some((font, id));
        }
        line
    }

    fn wrap<'c>(&self, chars: &'c [char], width: Option<f32>) -> Vec<&'c [char]> {
        let (mut lines, mut start, mut x, mut cut) = (Vec::new(), 0, 0.0, None::<usize>);
        for (i, c) in chars.iter().enumerate() {
            if *c == '\n' {
                lines.push(&chars[start..i]);
                (start, x, cut) = (i + 1, 0.0, None);
                continue;
            }
            let advance = self.advance(self.pick(*c));
            if width.is_some_and(|w| x + advance > w) && i > start && !c.is_whitespace() {
                let at = cut.filter(|b| *b > start).unwrap_or(i);
                lines.push(&chars[start..at]);
                (start, cut) = (at, None);
                x = chars[at..i].iter().map(|c| self.advance(self.pick(*c))).sum();
            }
            x += advance;
            if breaks_after(*c) {
                cut = Some(i + 1);
            }
        }
        lines.push(&chars[start..]);
        lines
    }

    fn ellipsis(&self, chars: &[char], width: f32) -> Line {
        let mut kept = chars.to_vec();
        loop {
            while kept.last().is_some_and(|c| c.is_whitespace()) {
                kept.pop();
            }
            let line = self.line(&[&kept[..], &[ELLIPSIS]].concat());
            if line.width <= width || kept.is_empty() {
                return line;
            }
            kept.pop();
        }
    }
}

pub(crate) struct Plan<'f> {
    pub(crate) set: Typesetter<'f>,
    pub(crate) lines: Vec<Line>,
    pub(crate) block: f32,
    pub(crate) advance: f32,
    pub(crate) ascent: f32,
    pub(crate) descent: f32,
    pub(crate) margin: [f32; 3],
    pub(crate) width: u32,
    pub(crate) height: u32,
}

impl Plan<'_> {
    pub(crate) fn lines(&self) -> usize {
        self.lines.len()
    }

    pub(crate) fn widest(&self) -> f32 {
        self.lines.iter().map(|l| l.width).fold(0.0, f32::max)
    }
}

pub(crate) fn plan<'f>(
    fonts: &'f [FontArc],
    text: &str,
    px: f32,
    k: f32,
    layout: &Layout,
) -> Option<Plan<'f>> {
    let scale = PxScale::from(px.clamp(1.0, 1024.0));
    let first = fonts.first()?.as_scaled(scale);
    let whole = (layout.whole || layout.hinted).then_some(k.max(1e-3));
    let set = Typesetter { fonts, scale, spacing: layout.spacing * k, whole, fixed: layout.hinted };
    let advance = layout.line_height.map_or(first.height() + first.line_gap(), |h| h * px);
    let limit = layout.wrap.map(|w| w.width * k);
    let chars: Vec<char> = text.chars().take(16_384).collect();
    let pieces = set.wrap(&chars, limit);
    let rows = ((MAX_EDGE as f32 / advance.max(1.0)).ceil() as usize)
        .min(layout.wrap.and_then(|w| w.lines).map_or(usize::MAX, |n| n as usize));
    let cut = pieces.len() > rows;
    let mut lines: Vec<Line> = pieces.iter().take(rows).map(|p| set.line(p)).collect();
    if cut && layout.wrap.is_some_and(|w| w.ellipsis) {
        let last = pieces[rows - 1];
        lines[rows - 1] = set.ellipsis(last, limit.unwrap_or(f32::MAX));
    }
    if text.trim().is_empty() {
        return None;
    }
    let block =
        limit.unwrap_or_else(|| lines.iter().map(|l| l.width).fold(0.0, f32::max)).min(MAX_EDGE as f32);
    let [bx, by] = layout.backing.map_or([0.0; 2], |(_, padding, _)| padding.map(|p| p * k));
    let margin = (layout.padding + layout.reach) * k + 1.0;
    let width = ((block + 2.0 * (bx + margin)).ceil() as u32).min(MAX_EDGE);
    let height = ((advance * lines.len().max(1) as f32 + 2.0 * (by + margin)).ceil() as u32).min(MAX_EDGE);
    let (ascent, descent) = (first.ascent(), first.descent());
    Some(Plan { set, lines, block, advance, ascent, descent, margin: [margin, bx, by], width, height })
}

pub(crate) fn ppem(font: &FontArc, scale: PxScale) -> Option<f32> {
    let upem = font.units_per_em()?;
    Some((font.as_scaled(scale).h_scale_factor() * upem * 64.0).round() / 64.0)
}

pub(crate) fn fixed(font: &FontArc, scale: PxScale) -> Option<i64> {
    let upem = font.units_per_em()? as i64;
    Some(((((ppem(font, scale)? * 64.0) as i64) << 16) + upem / 2) / upem)
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
