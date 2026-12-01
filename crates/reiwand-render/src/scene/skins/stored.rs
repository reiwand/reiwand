use super::super::SceneView;
use crate::Renderer;
use reiwand_scene::{Content, FilterValues, Frame};
use std::collections::HashSet;

impl Renderer {
    pub(crate) fn stored_pictures(&self, view: &mut SceneView, frame: &Frame<'_>) {
        let mut used = HashSet::new();
        for d in &frame.draws {
            let Content::Image { asset, filter: FilterValues::Stored, .. } = &d.content else { continue };
            let id = asset.as_ref();
            let Some(pixels) = view.sources.get(id) else { continue };
            let mipped = view.images.get(id).is_some_and(|i| i.0.texture.mip_level_count() > 1);
            let raw = self.upload_pixels(pixels, true, Some(mipped));
            if let Some(raw) = raw.map(|raw| if mipped { self.mipped(&raw, Some(pixels)) } else { raw }) {
                view.pool.stored.insert(id.to_owned(), raw);
                used.insert(id);
            }
        }
        view.pool.stored.retain(|id, _| used.contains(id.as_str()));
    }
}
