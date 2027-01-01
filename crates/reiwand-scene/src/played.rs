use crate::{Kind, MAX_SOUNDS, Runtime, SoundCommand, SoundControl, Voice};
use std::cell::RefCell;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Taken {
    pub(crate) since: Option<f64>,
    offset: f64,
}

#[derive(Debug, Default)]
pub(crate) struct Played {
    taken: Vec<Option<Taken>>,
    volumes: Vec<f32>,
    voices: RefCell<Vec<Voice>>,
}

impl Played {
    pub(crate) fn taken(&self, i: usize) -> Option<Taken> {
        self.taken.get(i).copied().flatten()
    }

    pub(crate) fn volume(&self, i: usize) -> f32 {
        self.volumes.get(i).copied().unwrap_or(1.0)
    }
}

impl Runtime {
    fn sound_ids(&self) -> Vec<&str> {
        let sounds = self.scene.layers().filter(|l| matches!(l.kind, Kind::Sound(_)));
        sounds.map(|l| l.id.as_str()).take(MAX_SOUNDS).collect()
    }

    pub(crate) fn play_sounds(&mut self, controls: &BTreeMap<String, SoundControl>) {
        let (ids, t) = (self.sound_ids(), self.time());
        let found: Vec<(usize, &SoundControl)> =
            controls.iter().filter_map(|(id, c)| Some((ids.iter().position(|s| s == id)?, c))).collect();
        let n = ids.len();
        self.played.taken.resize(n, None);
        self.played.volumes.resize(n, 1.0);
        let heard = match found.iter().any(|(_, c)| !c.commands.is_empty()) {
            true => self.voices().0,
            false => Vec::new(),
        };
        for (i, control) in found {
            if let Some(v) = control.volume.filter(|v| v.is_finite()) {
                self.played.volumes[i] = v.clamp(0.0, 1.0);
            }
            if control.commands.is_empty() {
                continue;
            }
            let sound = self.scene.sounds().nth(i).filter(|s| s.play_on.is_some());
            let onset = if sound.is_some() { self.onsets[i] } else { self.gates.borrow()[i] };
            let since = onset.filter(|_| heard.get(i).is_some_and(|v| v.play));
            let taken = self.played.taken[i].get_or_insert(Taken { since, offset: 0.0 });
            for command in &control.commands {
                match command {
                    SoundCommand::Play => {
                        let at = taken.since.map_or(taken.offset, |s| t - s);
                        let over = self.lists.get(i).is_some_and(|list| list.ended(at));
                        taken.since = if over { Some(t) } else { taken.since.or(Some(t - taken.offset)) };
                    }
                    SoundCommand::Pause => {
                        if let Some(s) = taken.since.take() {
                            taken.offset = t - s;
                        }
                    }
                    SoundCommand::Stop => *taken = Taken { since: None, offset: 0.0 },
                }
            }
        }
    }

    pub fn sounds_playing(&self) -> Vec<String> {
        let mut out = Vec::new();
        self.fill_sounds(&mut out);
        out
    }

    pub fn fill_sounds(&self, out: &mut Vec<String>) {
        if self.onsets.is_empty() {
            return out.clear();
        }
        let mut voices = self.played.voices.borrow_mut();
        self.voices_into(&mut voices);
        let known = |i: usize| self.lists.get(i).is_some_and(|l| l.lengths.iter().all(|s| *s > 0.0));
        let on = |i: usize| voices.get(i).is_some_and(|v| v.play) && known(i);
        if !(0..voices.len()).any(on) {
            return out.clear();
        }
        let ids = self.sound_ids().into_iter().enumerate().filter(|(i, _)| on(*i)).map(|(_, id)| id);
        let mut n = 0;
        for id in ids {
            match out.get_mut(n) {
                Some(kept) if kept == id => {}
                Some(kept) => id.clone_into(kept),
                None => out.push(id.to_owned()),
            }
            n += 1;
        }
        out.truncate(n);
    }
}
