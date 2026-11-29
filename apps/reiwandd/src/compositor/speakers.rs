use super::Settings;
use super::output::Output;
use super::scene::SceneState;
use super::state::State;
use reiwand_scene::VOLUME;
use reiwand_video::Soundtrack;
use speaker::{LINGER, RESYNC};
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

mod speaker;

pub(super) use speaker::Speaker;

type Chosen = BTreeMap<PathBuf, (String, bool, f64)>;

pub(super) fn choose(shown: Vec<(String, PathBuf, bool, f64)>, settings: Settings, locked: bool) -> Chosen {
    let mut chosen = Chosen::new();
    let volume = |level: f64| if settings.muted { 0.0 } else { settings.volume * settings.duck * level };
    let heard = shown.into_iter().filter(|_| settings.scene_sound);
    let rank = |(_, live, volume): &(String, bool, f64)| (*volume > 0.0, *live);
    for (name, pack, active, level) in heard {
        let entry = (name, active && !locked, volume(level));
        match chosen.entry(pack) {
            Entry::Occupied(mut was) if rank(&entry) > rank(was.get()) => *was.get_mut() = entry,
            Entry::Occupied(_) => {}
            Entry::Vacant(place) => _ = place.insert(entry),
        }
    }
    chosen
}

fn keep(speakers: &mut BTreeMap<PathBuf, Speaker>, chosen: &Chosen, now: Instant) {
    speakers
        .retain(|path, s| chosen.contains_key(path) && s.quiet.is_none_or(|at| at + s.fade + LINGER > now));
}

fn sounding(o: &Output) -> Option<&SceneState> {
    o.shown.scene.as_ref().filter(|s| !s.spec.pack.sounds.is_empty())
}

fn ticks(outputs: &BTreeMap<String, Output>, chosen: Chosen) -> impl Iterator<Item = Instant> + '_ {
    let live = chosen.into_values().filter(|(_, live, volume)| *live && *volume > 0.0);
    live.filter_map(|(name, ..)| sounding(outputs.get(&name)?)?.heard)
}

fn level(o: &Output) -> f64 {
    let percent = o.shown.scene.as_ref().and_then(|s| s.spec.values.get(VOLUME)?.as_f64());
    let own = o.shown.scene.as_ref().map_or(1.0, |s| s.spec.heard);
    percent.map_or(1.0, |v| (v / 100.0).clamp(0.0, 1.0)) * own
}

impl State {
    fn chosen(&self) -> Chosen {
        let live =
            |name: &String, o: &Output| o.active && !o.covered && o.watched(self.exporter.is_streaming(name));
        let shown = (self.outputs.iter()).filter_map(|(name, o)| {
            Some((name.clone(), sounding(o)?.spec.pack.path.clone(), live(name, o), level(o)))
        });
        choose(shown.collect(), self.settings, self.locked)
    }

    pub(super) fn sync_sounds(&mut self) {
        let (now, exporter) = (Instant::now(), &self.exporter);
        let unwatched = self.outputs.iter_mut().filter(|(name, o)| !o.watched(exporter.is_streaming(name)));
        for scene in unwatched.filter_map(|(_, o)| o.shown.scene.as_mut()) {
            if !scene.spec.pack.sounds.is_empty() {
                scene.hold();
            }
        }
        let (chosen, power) = (self.chosen(), self.power);
        keep(&mut self.speakers, &chosen, now);
        for (path, (name, live, volume)) in chosen {
            let Some(o) = self.outputs.get_mut(&name) else { continue };
            let interval = Duration::from_secs(1) / o.fps(power);
            let Some(scene) = o.shown.scene.as_mut() else { continue };
            let resync = self.speakers.get(&path).is_some_and(|s| s.playing && s.synced + RESYNC <= now);
            let heard = live && (resync || scene.heard.is_some_and(|at| at <= now));
            if heard {
                scene.hear(interval, now);
            }
            if self.speakers.get(&path).is_some_and(|s| !Arc::ptr_eq(&s.pack, &scene.spec.pack)) {
                self.speakers.remove(&path);
            }
            let ended =
                self.speakers.get(&path).and_then(|s| s.track.as_ref()).is_some_and(Soundtrack::quiet);
            let silent = ended || scene.voices.iter().all(|v| !v.play || v.volume <= 0.0);
            let speaker = match self.speakers.entry(path) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(_) if !live || silent || volume <= 0.0 => continue,
                Entry::Vacant(entry) => {
                    entry.insert(Speaker::open(&scene.spec.pack, &scene.voices, &scene.tracks(), volume))
                }
            };
            speaker.output = name;
            speaker.quiet = silent.then(|| speaker.quiet.unwrap_or(now));
            if heard || speaker.voices != scene.voices {
                speaker.follow(&scene.voices, now);
            }
            speaker.apply(live, volume, now);
        }
    }

    pub(super) fn heard(&self) -> impl Iterator<Item = Instant> + '_ {
        ticks(&self.outputs, self.chosen()).chain(self.speakers.values().filter_map(Speaker::due))
    }

    pub(super) fn sound(&self, name: &str, o: &Output) -> &'static str {
        let Some(scene) = sounding(o) else { return "" };
        match self.speakers.get(&scene.spec.pack.path) {
            Some(s) if s.hushed.is_some() => "off",
            Some(s) if s.output != name => "elsewhere",
            Some(s) if s.playing => "playing",
            Some(s) if s.silenced(Instant::now()) => "off",
            Some(_) => "paused",
            None => "off",
        }
    }
}

#[cfg(test)]
mod tests;
