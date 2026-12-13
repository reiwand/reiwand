use reiwand_audio::{Played, Track};
use reiwand_mix::{Clip, Mix, RATE, Source};
use reiwand_scene::{Runtime, Scene, Voice};
use std::collections::BTreeMap;
use std::sync::Arc;

pub type OwnSound = BTreeMap<String, (f32, Arc<Clip>)>;

pub(super) struct Sung {
    mix: Mix,
    voices: Vec<Voice>,
    bytes: Vec<u8>,
}

pub(super) fn silence() -> Arc<Track> {
    Arc::new(Track::new(RATE, 0, 2, &[]))
}

impl Sung {
    pub(super) fn start(scene: &Scene, own: &OwnSound, runtime: &mut Runtime) -> Sung {
        runtime.set_lengths(own.iter().map(|(id, (seconds, _))| (id.clone(), *seconds)).collect());
        let fades = scene.sounds().map(|s| (s.fade_in, s.fade_out));
        let lists = runtime.playlists().iter().cloned().zip(fades);
        let tracks: Vec<_> =
            lists.map(|(list, (fade_in, fade_out))| reiwand_mix::Track { list, fade_in, fade_out }).collect();
        let mut mix = Mix::new(&tracks);
        for (lane, sound) in scene.sounds().enumerate() {
            for (clip, id) in sound.clips().enumerate() {
                if let Some((_, held)) = own.get(id) {
                    mix.load(lane, clip, Source::Memory(held.clone()));
                }
            }
        }
        Sung { mix, voices: Vec::new(), bytes: Vec::new() }
    }

    pub(super) fn play(&mut self, runtime: &Runtime, until: f64, heard: &mut Played) {
        runtime.voices_into(&mut self.voices);
        let first = self.mix.frames;
        self.mix.set(&self.voices, first as f64);
        let frames = ((until.max(0.0) * f64::from(RATE)).round() as u64).saturating_sub(first);
        self.bytes.clear();
        self.bytes.resize(frames as usize * 4, 0);
        self.mix.fill(&mut self.bytes);
        heard.add(first as usize, &self.bytes);
    }
}
