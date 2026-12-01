use ab_glyph::{Font, FontArc, GlyphId, PxScale};
use ab_glyph_rasterizer::{Point, Rasterizer, point};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{
    DrawSettings, Engine, HintingInstance, HintingOptions, OutlinePen, SmoothMode, Target,
};
use skrifa::raw::types::Tag;
use skrifa::raw::{FileRef, TableProvider};
use skrifa::{FontRef, MetadataProvider, OutlineGlyphCollection};

const SAMPLES: u32 = 256;
const EDGE: usize = 4096;

enum Step {
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
}

struct Pen {
    steps: Vec<(Point, Step)>,
    first: Point,
    last: Point,
    low: [f32; 2],
    high: [f32; 2],
}

impl Pen {
    fn p(&mut self, x: f32, y: f32) -> Point {
        let q = point(x, -y);
        self.low = [self.low[0].min(q.x), self.low[1].min(q.y)];
        self.high = [self.high[0].max(q.x), self.high[1].max(q.y)];
        q
    }

    fn step(&mut self, end: Point, step: Step) {
        self.steps.push((self.last, step));
        self.last = end;
    }
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.close();
        self.first = self.p(x, y);
        self.last = self.first;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let a = self.p(x, y);
        self.step(a, Step::Line(a));
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        let (c, a) = (self.p(cx0, cy0), self.p(x, y));
        self.step(a, Step::Quad(c, a));
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        let (c, d, a) = (self.p(cx0, cy0), self.p(cx1, cy1), self.p(x, y));
        self.step(a, Step::Cubic(c, d, a));
    }

    fn close(&mut self) {
        if self.last != self.first {
            let first = self.first;
            self.step(first, Step::Line(first));
        }
    }
}

fn same(font: &FontArc, face: &FontRef) -> bool {
    let m = face.metrics(Size::unscaled(), LocationRef::default());
    let count = font.glyph_count() as u32;
    if m.glyph_count != count || font.units_per_em() != Some(f32::from(m.units_per_em)) {
        return false;
    }
    let widths = face.glyph_metrics(Size::unscaled(), LocationRef::default());
    (0..count).step_by((count / SAMPLES).max(1) as usize).all(|i| {
        let ours = font.h_advance_unscaled(GlyphId(i as u16));
        widths.advance_width(skrifa::GlyphId::new(i)).is_some_and(|w| (w - ours).abs() < 0.5)
    })
}

fn face(font: &FontArc) -> Option<FontRef<'_>> {
    match FileRef::new(font.font_data()).ok()? {
        FileRef::Font(f) => Some(f),
        FileRef::Collection(c) => c.iter().flatten().find(|f| same(font, f)),
    }
}

pub(crate) struct Hinter<'f> {
    faces: Vec<Option<(OutlineGlyphCollection<'f>, HintingInstance)>>,
}

impl<'f> Hinter<'f> {
    pub(crate) fn new(fonts: &'f [FontArc], scale: PxScale) -> Hinter<'f> {
        let target = Target::Smooth {
            mode: SmoothMode::Normal,
            symmetric_rendering: true,
            preserve_linear_metrics: false,
        };
        let one = |font: &'f FontArc| {
            let ppem = crate::text::ppem(font, scale)?;
            let face = face(font)?;
            let coded = [b"fpgm", b"prep"].iter().any(|t| face.table_data(Tag::new(t)).is_some());
            let own = coded || face.maxp().ok().and_then(|m| m.max_size_of_instructions()) != Some(0);
            let engine = if own { Engine::Interpreter } else { Engine::Auto(None) };
            let outlines = face.outline_glyphs();
            let options = HintingOptions { engine, target };
            let instance = HintingInstance::new(&outlines, Size::new(ppem), LocationRef::default(), options);
            Some((outlines, instance.ok()?))
        };
        Hinter { faces: fonts.iter().map(one).collect() }
    }

    pub(crate) fn shape(&self, font: usize, id: GlyphId) -> Option<Shape> {
        let Some(Some((outlines, instance))) = self.faces.get(font) else { return None };
        let glyph = outlines.get(skrifa::GlyphId::new(u32::from(id.0)))?;
        let origin = point(0.0, 0.0);
        let (low, high) = ([f32::MAX; 2], [f32::MIN; 2]);
        let mut pen = Pen { steps: Vec::new(), first: origin, last: origin, low, high };
        glyph.draw(DrawSettings::hinted(instance, false), &mut pen).ok()?;
        pen.close();
        Some(Shape { steps: pen.steps, low: pen.low, high: pen.high })
    }
}

pub(crate) struct Shape {
    steps: Vec<(Point, Step)>,
    low: [f32; 2],
    high: [f32; 2],
}

impl Shape {
    pub(crate) fn cbox(&self) -> Option<[i32; 4]> {
        let [x0, y0] = self.low.map(|v| v.floor() as i32);
        let [x1, y1] = self.high.map(|v| v.ceil() as i32);
        (!self.steps.is_empty()).then_some([x0, y0, x1, y1])
    }

    pub(crate) fn fill(&self, at: [i32; 2], mut put: impl FnMut(i32, i32, u8)) {
        let Some([x0, y0, x1, y1]) = self.cbox() else { return };
        let w = ((x1 - x0) as usize + 1).min(EDGE);
        let h = ((y1 - y0) as usize + 1).min(EDGE);
        let mut ras = Rasterizer::new(w, h);
        let o = |q: Point| point(q.x - x0 as f32, q.y - y0 as f32);
        for (from, step) in &self.steps {
            match *step {
                Step::Line(a) => ras.draw_line(o(*from), o(a)),
                Step::Quad(c, a) => crate::flat::flat(&mut ras, [o(*from), o(c), o(c), o(a)], true),
                Step::Cubic(c, d, a) => crate::flat::flat(&mut ras, [o(*from), o(c), o(d), o(a)], false),
            }
        }
        ras.for_each_pixel_2d(|x, y, c| put(at[0] + x0 + x as i32, at[1] + y0 + y as i32, level(c)));
    }
}

pub(crate) fn level(c: f32) -> u8 {
    (c.clamp(0.0, 1.0) * 256.0).floor().min(255.0) as u8
}
