use super::super::tap::Stages;
use super::wall::local_wall;
use reiwand_audio::Track;
use reiwand_scene::{MediaState, Quality};
use std::sync::Arc;

const PRESS_FROM: f32 = 0.4;
const PRESS_TO: f32 = 0.7;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trace {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub click: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ListenRows {
    pub listen: usize,
    pub frames: Vec<Option<[f32; reiwand_scene::BANDS]>>,
    pub frames_32: Vec<Option<[f32; 32]>>,
    pub frames_16: Vec<Option<[f32; 16]>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rehearsal {
    pub quality: Quality,
    pub battery: bool,
    pub calm: bool,
    pub edge: u32,
    pub screen: Option<(u32, u32)>,
    pub time: f64,
    pub wall: f64,
    pub lang: String,
    pub script_host: Option<super::super::scripted::ScriptHost>,
    pub media: Option<MediaState>,
    pub audio: Option<Arc<Track>>,
    pub own: Option<Arc<super::OwnSound>>,
    pub frames: usize,
    pub fps: u32,
    pub pointer: Option<Trace>,
    pub simulate: bool,
    pub stages: Option<Stages>,
    pub births: super::super::swarm::BirthsInput,
    pub heard: Vec<ListenRows>,
}

impl Default for Rehearsal {
    fn default() -> Rehearsal {
        Rehearsal {
            quality: Quality::Q3,
            battery: false,
            calm: false,
            edge: 1280,
            screen: None,
            time: 0.0,
            wall: local_wall(),
            lang: "en".into(),
            script_host: None,
            media: None,
            audio: None,
            own: None,
            frames: 1,
            fps: 30,
            pointer: None,
            simulate: false,
            stages: None,
            births: Default::default(),
            heard: Vec::new(),
        }
    }
}

impl Rehearsal {
    pub fn level(&self) -> Quality {
        match self.battery {
            true => self.quality.on_battery(),
            false => self.quality,
        }
    }

    pub fn rate(&self) -> u32 {
        let fps = self.fps.clamp(1, 240);
        if self.battery { fps.min(60) } else { fps }
    }

    pub fn pointer_at(&self, frame: usize) -> (Option<[f32; 2]>, u8) {
        let Some(trace) = self.pointer else { return (None, 0) };
        let along = frame as f32 / self.frames.saturating_sub(1).max(1) as f32;
        let pos = [0, 1].map(|i| trace.from[i] + (trace.to[i] - trace.from[i]) * along);
        let pressed = trace.click && (PRESS_FROM..PRESS_TO).contains(&along);
        (Some(pos), u8::from(pressed))
    }
}

impl Rehearsal {
    pub(super) fn give_heard(&self, runtime: &mut reiwand_scene::Runtime, frame: usize) {
        if self.heard.is_empty() {
            return;
        }
        runtime.rehear();
        for l in &self.heard {
            if let Some(Some(row)) = l.frames.get(frame) {
                runtime.give_heard(l.listen, *row);
            }
            if let Some(Some(row)) = l.frames_32.get(frame) {
                runtime.give_reduced(l.listen, row);
            }
            if let Some(Some(row)) = l.frames_16.get(frame) {
                runtime.give_reduced(l.listen, row);
            }
        }
    }
}
