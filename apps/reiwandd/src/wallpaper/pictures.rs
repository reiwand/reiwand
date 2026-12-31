use super::{Upload, modified};
use crate::compositor::Picture;
use crate::daemon::Daemon;
use anyhow::Context;
use image::RgbaImage;
use reiwand_core::Fit;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

impl Daemon {
    pub(super) fn picture(
        &self,
        output: &str,
        file: PathBuf,
        (size, fit): ((u32, u32), Fit),
        uploaded: Option<Upload>,
    ) -> anyhow::Result<(Picture, Upload)> {
        let modified = modified(&file)?;
        let edit = self.edit_for(&file);
        let fit = edit.as_ref().and_then(|e| e.fit).filter(|_| fit != Fit::Span).unwrap_or(fit);
        let place = self.place(output, fit, edit.as_deref());
        let max = self.compositor.max_edge();
        let edge = || reiwand_render::needed_edge(&file, edit.as_deref(), &place, (fit, size), max);
        let depth =
            edit.as_deref().filter(|e| e.needs_depth()).and_then(|e| self.depth_for(&file, e, edge()));
        let upload = (size, fit, file.clone(), modified, edit.clone(), place.clone());
        let pixels = (uploaded.as_ref() != Some(&upload))
            .then(|| self.load_image(&file, modified, Some(edge())))
            .transpose()?;
        pixels.iter().for_each(|image| self.keep_decoded(&file, image));
        Ok((Picture { file, modified, pixels, edit, place, depth }, upload))
    }

    pub(crate) fn load_image(
        &self,
        path: &Path,
        modified: Option<SystemTime>,
        edge: Option<u32>,
    ) -> anyhow::Result<Arc<RgbaImage>> {
        let cached =
            self.state().images.get(path).filter(|(m, _)| *m == modified).and_then(|(_, w)| w.upgrade());
        if let Some(image) = cached.filter(|i| edge.is_none_or(|e| i.width().max(i.height()) + 2 >= e)) {
            crate::timed::reused();
            return Ok(image);
        }
        let (max_edge, start) = (self.compositor.max_edge(), std::time::Instant::now());
        let image = reiwand_render::decode_image(path, edge.map_or(max_edge, |e| e.min(max_edge)))
            .with_context(|| format!("cannot decode {}", path.display()))?;
        tracing::debug!("decoded a picture");
        crate::timed::pictures(start.elapsed(), 0, 1);
        let image = Arc::new(image);
        let mut st = self.state();
        st.images.retain(|_, (_, weak)| weak.strong_count() > 0);
        st.images.insert(path.to_owned(), (modified, Arc::downgrade(&image)));
        Ok(image)
    }
}
