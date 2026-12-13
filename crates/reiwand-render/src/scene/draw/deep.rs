use super::super::chains::lock;
use super::super::item::{Item, Rect};
use super::super::paint::{Painter, Target};
use super::super::pipes::{Mode, Shader};
use super::super::{Op, Src};
use crate::Renderer;
use reiwand_scene::{Blend, BlendSpace};
use wgpu::{Features, TextureFormat, TextureFormatFeatureFlags, TextureUsages};

pub(crate) const DEEP: TextureFormat = TextureFormat::Rgba16Unorm;
const STORED: u32 = 3 << 6;

impl Painter<'_, '_, '_> {
    pub(crate) fn ends_direct(&self, i: usize) -> bool {
        let d = &self.frame.draws[i];
        let plain = d.blend == Blend::Normal && d.mask.is_none();
        plain && !d.effects.is_empty() && deep_for(self.r, self.format)
    }

    pub(crate) fn deepen(&mut self, i: usize, src: Src) -> Src {
        if !self.ends_direct(i) || self.format_of(src) == DEEP {
            return src;
        }
        let Some(Op::Effect(f)) = self.ops.last() else { return src };
        if f.target != src || f.load || f.mode != Mode::Replace || f.scissor.is_some() {
            return src;
        }
        let key = (f.shader, f.mode, DEEP);
        if matches!(f.shader, Shader::Own(..)) && !lock(&self.r.pipes().shelf).cache.contains_key(&key) {
            return src;
        }
        let Some(deep) = self.borrow(self.size_of(src), DEEP).map(Src::Pool) else { return src };
        if let Some(Op::Effect(f)) = self.ops.last_mut() {
            f.target = deep;
        }
        self.release(src);
        deep
    }

    pub(crate) fn deep(&self, i: usize, src: Src, atop: bool) -> bool {
        !atop && self.ends_direct(i) && self.format_of(src) == DEEP
    }

    pub(crate) fn blend_over(&mut self, item: &mut Item, bounds: Rect, target: Target) -> (Mode, Src) {
        let (mode, back) = self.blend(item, (Blend::Normal, Some(BlendSpace::Srgb)), bounds, target, false);
        item.mode[0] = (Blend::Normal as u32 | STORED) as f32;
        (mode, back)
    }
}

pub(crate) fn deep_for(r: &Renderer, format: TextureFormat) -> bool {
    let shallow = matches!(format, TextureFormat::Rgba8Unorm | TextureFormat::Bgra8Unorm);
    let wanted = Features::TEXTURE_FORMAT_16BIT_NORM | Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;
    let can = r.gpu.get_texture_format_features(DEEP);
    let can = can.allowed_usages.contains(TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING)
        && can.flags.contains(TextureFormatFeatureFlags::FILTERABLE);
    shallow && can && r.device.features().contains(wanted)
}

impl Renderer {
    #[doc(hidden)]
    pub fn blends_effect_results_once(&self) -> bool {
        deep_for(self, TextureFormat::Rgba8Unorm)
    }
}
