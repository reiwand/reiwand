use super::super::scene::SceneState;
use reiwand_render::Renderer;
use reiwand_scene::{Memory, Remembered};
use std::path::PathBuf;

pub(in crate::compositor) struct Levels {
    memory: Memory,
    card: (String, String),
    path: Option<PathBuf>,
}

impl Levels {
    pub(in crate::compositor) fn new(renderer: &Renderer) -> Levels {
        let card = renderer.calibration().map(|c| (c.adapter.clone(), c.driver.clone()));
        let card = card.unwrap_or_else(|| (renderer.adapter().to_owned(), String::new()));
        let path = if cfg!(test) { None } else { reiwand_core::quality_levels() };
        Levels { memory: Memory::read(path.as_deref()), card, path }
    }

    fn card(&self) -> (&str, &str) {
        (&self.card.0, &self.card.1)
    }

    pub(in crate::compositor) fn kept(&self, scene: &SceneState) -> Remembered {
        self.memory.kept(self.card(), &scene.scene_key())
    }

    pub(in crate::compositor) fn keep(&mut self, scene: &SceneState, kept: Remembered) {
        let card = (self.card.0.clone(), self.card.1.clone());
        if !self.memory.keep((&card.0, &card.1), &scene.scene_key(), kept) {
            return;
        }
        if let Some(path) = self.path.as_deref()
            && let Err(e) = self.memory.save(path)
        {
            tracing::warn!("cannot keep the scene quality levels: {}", e.kind());
            tracing::debug!(path = %path.display(), "{e}");
        }
    }
}
