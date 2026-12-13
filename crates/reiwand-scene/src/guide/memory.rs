use super::Remembered;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

const CARDS: usize = 8;
const SCENES: usize = 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub adapter: String,
    pub driver: String,
    pub scenes: BTreeMap<String, Remembered>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Memory {
    cards: Vec<Card>,
}

impl Memory {
    pub fn read(path: Option<&Path>) -> Memory {
        path.and_then(|p| reiwand_core::stored::read(p).ok().flatten()).unwrap_or_default()
    }

    pub fn kept(&self, (adapter, driver): (&str, &str), scene: &str) -> Remembered {
        let card = self.cards.iter().find(|c| c.adapter == adapter && c.driver == driver);
        card.and_then(|c| c.scenes.get(scene)).copied().unwrap_or(Remembered::FIRST)
    }

    pub fn keep(&mut self, (adapter, driver): (&str, &str), scene: &str, kept: Remembered) -> bool {
        if self.kept((adapter, driver), scene) == kept {
            return false;
        }
        let at = self.cards.iter().position(|c| c.adapter == adapter);
        let mut card = at.map(|i| self.cards.remove(i)).filter(|c| c.driver == driver).unwrap_or_else(|| {
            Card { adapter: adapter.into(), driver: driver.into(), scenes: BTreeMap::new() }
        });
        if card.scenes.len() >= SCENES && !card.scenes.contains_key(scene) {
            card.scenes.pop_first();
        }
        card.scenes.insert(scene.into(), kept);
        self.cards.insert(0, card);
        self.cards.truncate(CARDS);
        true
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        path.parent().map_or(Ok(()), std::fs::create_dir_all)?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, reiwand_core::stored::text(self)?)?;
        std::fs::rename(&tmp, path)
    }
}
