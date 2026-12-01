use super::super::item::{Item, toned};
use super::super::paint::Painter;
use super::super::skins::size::margins;
use super::super::{Image, Src};
use reiwand_scene::{AlphaMix, Content, FilterValues};

impl Painter<'_, '_, '_> {
    pub(crate) fn meshed(
        &mut self,
        i: usize,
        mut item: Item,
        size: [f32; 2],
        opacity: f32,
    ) -> Option<(&'static str, Item, Src)> {
        let d = &self.frame.draws[i];
        let Content::Mesh { layer, mix, sheet, texture, .. } = &d.content else { return None };
        let srgb = self.srgb;
        let skins = self.skins;
        let skin = skins.get(*layer)?;
        if skin.sheeted {
            self.sheet(i, layer, texture.as_deref());
        }
        let room = margins(size, skin.extent);
        let canvas = *mix == AlphaMix::Canvas && srgb;
        let raw = canvas && skin.looks == 3;
        let shown = if raw { &skin.raw } else { &skin.image };
        item.size[2] = 0.0;
        item.size[3] = f32::from(u8::from(srgb && !(canvas && *sheet) && !raw));
        (item.color, item.shape) = (toned(d.tint, d.brightness, srgb, opacity), [1.0, 0.0, 1.0, 1.0]);
        if let Some(uv) = skin.placed.and_then(|_| self.pinned_uv(i)) {
            return Some(("fs_texture", Item { uv, ..item }, self.ext(shown)));
        }
        if room == [0.0; 2] {
            return Some(("fs_picture", item, self.ext(shown)));
        }
        let [sx, sy] = room.map(|r| 1.0 / (1.0 + 2.0 * r));
        item.uv = [room[0] * sx, room[1] * sy, sx, sy];
        Some(("fs_texture", item, self.ext(shown)))
    }

    pub(crate) fn raw(&self, content: &Content<'_>) -> Option<Image> {
        let Content::Image { asset, filter: FilterValues::Stored, .. } = content else { return None };
        self.pool.stored.get(asset.as_ref()).cloned()
    }
}
