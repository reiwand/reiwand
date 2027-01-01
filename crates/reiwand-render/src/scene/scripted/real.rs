use super::super::SceneAssets;
use reiwand_scene::{Course, Fired, LayerRead, MAX_FIRED, Runtime, Scene};
use reiwand_script::{Error, Frame, Mode, Remote, Setup};
use serde_json::json;
use std::path::PathBuf;

const WARMUP: usize = 3;
const ZONE: &str = "UTC0";
const NOT_RUN: &str = "the scripts stopped because the sandboxed script host failed";

pub type ScriptHost = (PathBuf, Vec<String>);

pub fn serve_script_host() {
    reiwand_script::serve_if_asked();
}

#[derive(Default)]
pub(crate) struct Scripted {
    remote: Option<Remote>,
    hears: bool,
    fired: Vec<Fired>,
    ended: Vec<String>,
    courses: Vec<Course>,
    filmed: Vec<Course>,
    reads: Vec<(String, LayerRead)>,
    sounds: Vec<String>,
    pub(crate) console: Vec<String>,
    pub(crate) stopped: Vec<String>,
}

impl Scripted {
    pub(crate) fn start(
        scene: &Scene,
        assets: &SceneAssets,
        runtime: &Runtime,
        (locale, host): (&str, Option<&ScriptHost>),
    ) -> Option<Scripted> {
        if scene.scripts.is_empty() || assets.scripts.is_empty() {
            return None;
        }
        let wall = Some((runtime.wall(), ZONE.to_owned()));
        let setup = Setup { wall, ..Setup::new(scene, &assets.scripts, runtime.seed, (locale, &json!({}))) };
        let hears = reiwand_script::hears_media(scene);
        let remote = Some(Remote::start(&setup, host.cloned()));
        Some(Scripted { remote, hears, ..Scripted::default() })
    }

    pub(crate) fn warm(&mut self, runtime: &mut Runtime, shown: ([f32; 4], [u32; 2], u32, u8)) {
        (0..WARMUP).for_each(|_| self.step(runtime, shown));
    }

    pub(crate) fn step(
        &mut self,
        runtime: &mut Runtime,
        (view, screen, fps, quality): ([f32; 4], [u32; 2], u32, u8),
    ) {
        let Some(remote) = self.remote.as_mut() else { return };
        let room = MAX_FIRED.saturating_sub(self.fired.len());
        self.fired.extend(runtime.take_fired().into_iter().take(room));
        let room = MAX_FIRED.saturating_sub(self.ended.len());
        self.ended.extend(runtime.take_ended().into_iter().take(room));
        runtime.fill_playbacks(&mut self.courses);
        runtime.fill_reads(&mut self.reads);
        runtime.fill_sounds(&mut self.sounds);
        runtime.fill_videos(&mut self.filmed);
        let mut touches = runtime.take_touches();
        touches.truncate(reiwand_scene::MAX_TOUCHES);
        let rt = &*runtime;
        let frame = Frame {
            time: rt.time(),
            dt: rt.dt(),
            wall: rt.wall(),
            zone: ZONE,
            props: rt.props(),
            audio: rt.uses().audio.then(|| rt.audio()),
            heard: rt.heard(),
            reduced: rt.heard_reduced(),
            pointer: rt.pointer(),
            view,
            screen,
            mode: Mode::Wallpaper,
            fps,
            quality,
            calm: rt.reduced_motion(),
            timelines: &self.courses,
            fired: &self.fired,
            reads: &self.reads,
            sounds: &self.sounds,
            turn: rt.script().turn,
            videos: &self.filmed,
            ended: &self.ended,
            touches: &touches,
            media: self.hears.then(|| rt.media()),
            ..Frame::at(rt.time())
        };
        let answer = remote.step(&frame);
        self.fired.clear();
        self.ended.clear();
        match answer {
            Ok(mut out) => {
                self.console.append(&mut out.console);
                for why in out.stopped.drain(..) {
                    if !self.stopped.contains(&why) {
                        self.stopped.push(why);
                    }
                }
                runtime.set_script(out);
            }
            Err(e) => {
                let why = match (&e, self.console.is_empty()) {
                    (Error::Host(why), true) => format!("{NOT_RUN}: {why}"),
                    (Error::Disabled, true) => format!("{NOT_RUN} too many times"),
                    _ => e.to_string(),
                };
                if !self.stopped.contains(&why) {
                    self.stopped.push(why);
                }
                if matches!(e, Error::Host(_) | Error::Disabled) {
                    self.remote = None;
                }
            }
        }
    }
}
