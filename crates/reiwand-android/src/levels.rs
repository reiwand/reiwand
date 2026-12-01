use crate::power::Power;
use reiwand_core::QualityChoice;
use reiwand_scene::{Budget, Guide, Measure, Memory, Quality, Remembered, Why};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

static MEMORY: Mutex<Option<Memory>> = Mutex::new(None);

fn path() -> Option<PathBuf> {
    if cfg!(test) { None } else { crate::store::dir().ok().map(|dir| dir.join("quality.json")) }
}

fn card() -> (String, String) {
    let shared = reiwand_render::Renderer::shared().ok();
    let found = shared.and_then(|r| r.calibration()).map(|c| (c.adapter.clone(), c.driver.clone()));
    found.unwrap_or_default()
}

fn with<T>(act: impl FnOnce(&mut Memory, (&str, &str)) -> T) -> T {
    let mut held = MEMORY.lock().unwrap_or_else(PoisonError::into_inner);
    let memory = held.get_or_insert_with(|| Memory::read(path().as_deref()));
    let card = card();
    act(memory, (&card.0, &card.1))
}

fn keep(scene: &str, kept: Remembered) {
    with(|memory, card| {
        let saved = memory.keep(card, scene, kept).then(path).flatten().map(|p| memory.save(&p));
        if let Some(Err(e)) = saved {
            log::warn!("cannot keep the scene quality levels: {e}");
        }
    });
}

fn auto(budget: Budget, power: Power, kept: Quality) -> (Quality, Why) {
    let (quality, why) = Budget { choice: QualityChoice::Auto, ..budget }.level(kept);
    if power.ceiling() < quality { (power.ceiling(), Why::Heat) } else { (quality, why) }
}

pub(crate) struct Guided {
    pub(crate) guide: Guide,
    pub(crate) stalled: bool,
    kept: Option<Remembered>,
    shown: Option<(Quality, Why)>,
    preview: bool,
}

impl Guided {
    pub(crate) fn new(preview: bool) -> Guided {
        Guided { guide: Guide::default(), stalled: false, kept: None, shown: None, preview }
    }

    pub(crate) fn level(&mut self, scene: &str, budget: Budget, power: Power) -> (Quality, Why) {
        if self.preview {
            return (Quality::Q3, Why::Full);
        }
        let kept = *self.kept.get_or_insert_with(|| with(|memory, card| memory.kept(card, scene)));
        budget.choose(*self.shown.get_or_insert_with(|| auto(budget, power, kept.level)))
    }

    pub(crate) fn top(&self, budget: Budget, power: Power) -> Quality {
        auto(budget, power, Quality::Q3).0
    }

    pub(crate) fn unseen(&mut self, scene: &str) {
        let measured = std::mem::take(&mut self.guide).verdict();
        let (Some(kept), Some(shown)) = (self.kept, self.shown.take()) else { return };
        if self.preview || !crate::power::choice().is_auto() {
            return;
        }
        let settled = kept.settle(shown.0, measured);
        self.stalled |= measured == Measure::Still;
        if settled != kept {
            log::info!("scene quality {:?} → {:?} unseen ({})", kept.level, settled.level, measured.name());
            (self.kept, ()) = (Some(settled), keep(scene, settled));
        }
    }
}
