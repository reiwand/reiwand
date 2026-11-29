use crate::scenes::ScenePack;
use reiwand_scene::{Value, Voice};
use reiwand_video::{Event, Soundtrack, Track};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub(super) const LINGER: Duration = Duration::from_secs(5);
pub(super) const RESYNC: Duration = Duration::from_secs(1);
pub(super) const HUSH: Duration = Duration::from_millis(300);

pub(in crate::compositor) struct Speaker {
    pub(super) pack: Arc<ScenePack>,
    pub(super) output: String,
    pub(super) track: Option<Soundtrack>,
    pub(super) playing: bool,
    pub(super) volume: f64,
    pub(super) voices: Vec<Voice>,
    pub(super) fade: Duration,
    pub(super) quiet: Option<Instant>,
    pub(super) hushed: Option<Instant>,
    pub(super) synced: Instant,
}

impl Speaker {
    pub(super) fn open(pack: &Arc<ScenePack>, voices: &[Voice], tracks: &[Track], volume: f64) -> Speaker {
        let sounds: Vec<_> = pack.scene.sounds().collect();
        let file = |id: &str| pack.sounds.iter().position(|(sound, _)| sound == id);
        let lanes: Vec<(Vec<Option<usize>>, Track)> = (sounds.iter().zip(tracks))
            .map(|(s, track)| {
                let silent = s.play == Value::Fixed(false);
                (s.clips().map(|id| file(id).filter(|_| !silent)).collect(), track.clone())
            })
            .collect();
        let failed = |event| {
            if let Event::Error(e) = event {
                tracing::warn!("the scene sound stopped: {e}");
            }
        };
        let track = Soundtrack::open(&pack.clips, &lanes, voices, volume, failed);
        let track = track.inspect_err(|e| tracing::warn!("cannot play the scene sound: {e}")).ok();
        tracing::info!(scene = pack.props.id, "scene sound on");
        let fade = sounds.iter().map(|s| Duration::from_secs_f32(s.fade_out)).max().unwrap_or_default();
        let (pack, output, voices) = (pack.clone(), String::new(), voices.to_vec());
        let synced = Instant::now();
        let (quiet, hushed) = (None, None);
        Speaker { pack, output, track, playing: false, volume, voices, fade, quiet, hushed, synced }
    }

    pub(super) fn follow(&mut self, voices: &[Voice], now: Instant) {
        if self.voices != voices {
            self.track.iter().for_each(|t| t.set(voices));
            self.voices = voices.to_vec();
        }
        self.synced = now;
    }

    pub(super) fn faded(&self, now: Instant) -> bool {
        self.quiet.is_some_and(|at| at + self.fade <= now)
    }

    pub(super) fn apply(&mut self, live: bool, volume: f64, now: Instant) {
        self.hushed = (volume <= 0.0).then(|| self.hushed.unwrap_or(now));
        let (playing, track) = (live && !self.silenced(now), self.track.as_ref());
        if self.volume != volume {
            track.iter().for_each(|t| t.set_volume(volume));
            self.volume = volume;
        }
        if self.playing != playing {
            track.iter().for_each(|t| t.set_playing(playing));
            self.playing = playing;
        }
    }

    pub(super) fn silenced(&self, now: Instant) -> bool {
        self.faded(now) || self.hushed.is_some_and(|at| at + HUSH <= now)
    }

    pub(super) fn due(&self) -> Option<Instant> {
        let faded =
            self.quiet.map(|quiet| quiet + self.fade + if self.playing { Duration::ZERO } else { LINGER });
        let hushed = self.hushed.filter(|_| self.playing).map(|at| at + HUSH);
        let synced = self.playing.then_some(self.synced + RESYNC);
        faded.into_iter().chain(hushed).chain(synced).min()
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        tracing::info!(scene = self.pack.props.id, "scene sound off");
    }
}
