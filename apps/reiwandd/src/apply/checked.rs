use super::Media;
use crate::daemon::Daemon;
use crate::wallpaper::modified;
use anyhow::Context;
use image::RgbaImage;
use std::path::Path;
use std::sync::Arc;

pub type Checked = (Option<Arc<RgbaImage>>, Option<Arc<crate::scenes::ScenePack>>);

impl Daemon {
    pub fn check_media(&self, path: &Path) -> anyhow::Result<Checked> {
        self.check_media_while(path, &|| true)
    }

    pub fn check_media_while(
        &self,
        path: &Path,
        wanted: &(dyn Fn() -> bool + Sync),
    ) -> anyhow::Result<Checked> {
        anyhow::ensure!(path.is_file(), "{} is not a file", path.display());
        let file = match self.media_while(path.to_owned(), wanted)? {
            Media::Picture(file) => return Ok((Some(self.load_image(&file, modified(&file)?, None)?), None)),
            Media::Scene(pack) => return Ok((None, Some(pack))),
            Media::Web(_) => {
                return crate::pages::available().map(|_| (None, None)).map_err(|e| anyhow::anyhow!(e));
            }
            Media::Video(file, _) => file,
        };
        let size = reiwand_video::probe(&file).with_context(|| format!("cannot play {}", path.display()))?;
        tracing::debug!(path = %path.display(), ?size, "video accepted");
        Ok((None, None))
    }
}
