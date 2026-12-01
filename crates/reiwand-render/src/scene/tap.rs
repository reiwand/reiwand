use super::item::Item;
use super::paint::Painter;
use super::{Cached, Op, Src};
use crate::GpuImage;
use reiwand_scene::{Content, EffectDraw, EffectOutput, Within};
use std::ops::Range;

mod read;

const TAPPED: usize = usize::MAX;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stages {
    pub layer: String,
    pub frame: usize,
}

#[derive(Debug)]
pub struct LayerStage {
    pub name: String,
    pub straight: bool,
    pub format: String,
    pub picture: Option<image::DynamicImage>,
}

#[derive(Default)]
pub(crate) struct Taps {
    layer: Option<String>,
    taken: Vec<Taken>,
    last: Option<(Src, usize)>,
}

struct Taken {
    name: String,
    straight: bool,
    held: Held,
}

enum Held {
    Image(GpuImage),
    Copy(usize),
}

impl super::SceneView {
    pub(crate) fn tap(&mut self, layer: Option<&str>) {
        self.taps = Taps { layer: layer.map(str::to_owned), ..Taps::default() };
        if layer.is_some() {
            self.marks.clear();
        }
    }
}

impl Painter<'_, '_, '_> {
    pub(crate) fn tapping(&self, i: usize) -> bool {
        let d = &self.frame.draws[i];
        !d.hidden && self.taps.layer.as_deref().is_some_and(|l| d.layer.id == l)
    }

    pub(crate) fn taps_in(&self, range: Range<usize>) -> bool {
        self.taps.layer.is_some() && range.into_iter().any(|i| self.tapping(i))
    }

    pub(crate) fn tap_loaded(&mut self, i: usize, item: &Item, src: Src) {
        let posed = matches!(self.frame.draws[i].content, Content::Mesh { .. });
        let name = if posed { "posed mesh" } else { "loaded" };
        self.tap(i, || name.to_owned(), src, item.size[2] > 0.5);
    }

    pub(crate) fn tap_pass(&mut self, i: usize, e: &EffectDraw<'_>, n: usize, out: Src) {
        let sheet = if e.effect.over == Within::Sheet { "sheet " } else { "" };
        let name = || format!("{sheet}effect {} pass {}", e.descriptor.id, n + 1);
        self.tap(i, name, out, self.effects_straight(i) && sheet.is_empty());
    }

    pub(crate) fn tap_effects(&mut self, i: usize, list: &[EffectDraw<'_>], out: Src) {
        let sheet = if list[0].effect.over == Within::Sheet { "sheet " } else { "" };
        let ids: Vec<&str> = list.iter().map(|e| e.descriptor.id.as_str()).collect();
        let name = || format!("{sheet}effect {}", ids.join(" + "));
        self.tap(i, name, out, self.effects_straight(i) && sheet.is_empty());
    }

    fn effects_straight(&self, i: usize) -> bool {
        self.frame.draws[i].layer.effect_output == Some(EffectOutput::Straight)
    }

    pub(crate) fn tap(&mut self, i: usize, name: impl FnOnce() -> String, src: Src, straight: bool) {
        if !self.tapping(i) || self.taps.last == Some((src, self.ops.len())) {
            return;
        }
        let held = match src {
            Src::Ext(k) => Held::Image(self.exts[k].clone()),
            Src::Pool(_) | Src::Cache(_) | Src::State(..) | Src::Canvas => {
                let (size, format) = (self.size_of(src), self.format_of(src));
                let id = TAPPED - self.taps.taken.len();
                let tex = self.pool.take(&self.r.device, size, format);
                self.caches.insert(id, Cached { key: 0, tex });
                self.kept.push(id);
                self.ops.push(Op::Copy { from: src, to: Src::Cache(id), origin: [0, 0], size, at: [0, 0] });
                Held::Copy(id)
            }
            _ => return,
        };
        self.taps.last = Some((src, self.ops.len()));
        self.taps.taken.push(Taken { name: name(), straight, held });
    }

    fn format_of(&self, src: Src) -> wgpu::TextureFormat {
        let found = match src {
            Src::Pool(i) => Some(self.pool.busy[i].0.texture.format()),
            Src::Cache(k) => self.caches.get(&k).map(|c| c.tex.texture.format()),
            Src::State(k, side) => self.states.get(&k).map(|s| s.tex[side].texture.format()),
            _ => None,
        };
        found.unwrap_or(self.format)
    }
}
