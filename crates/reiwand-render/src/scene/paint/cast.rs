use super::super::molds::Mold;
use super::Painter;
use reiwand_scene::{Content, Draw};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;

impl Painter<'_, '_, '_> {
    fn shapes(&self, d: &Draw<'_>, mut each: impl FnMut(&Mold)) {
        if self.molds.is_empty() {
            return;
        }
        let mut see =
            |name: Option<&str>| name.and_then(|n| self.molds.get(n)).into_iter().for_each(&mut each);
        match &d.content {
            Content::Image { asset, .. } | Content::Video { asset, .. } => see(Some(asset)),
            Content::Mesh { texture, .. } => see(texture.as_deref()),
            _ => {}
        }
        see(d.mask_texture.as_deref());
        if let Some(l) = &d.lit {
            [l.normal, l.env, l.roughness_map, l.emissive_map].into_iter().for_each(&mut see);
        }
        for e in &self.frame.effects[d.effects.clone()] {
            see(e.mask_texture.as_deref());
            e.textures.iter().for_each(|(_, name)| see(Some(name)));
            e.descriptor.params.iter().for_each(|p| see(p.named(e.effect)));
        }
    }

    pub(crate) fn cast_of(&self, d: &Draw<'_>) -> u64 {
        let mut h = DefaultHasher::new();
        self.shapes(d, |m| m.generation.hash(&mut h));
        h.finish()
    }

    pub(crate) fn recast(&self, range: Range<usize>) -> bool {
        let mut fresh = false;
        self.frame.draws[range].iter().for_each(|d| self.shapes(d, |m| fresh |= m.fresh));
        fresh
    }

    pub(crate) fn plays(&self, d: &Draw<'_>) -> bool {
        matches!(&d.content, Content::Video { asset, .. } if !self.molds.contains_key(asset.as_ref()))
    }
}
