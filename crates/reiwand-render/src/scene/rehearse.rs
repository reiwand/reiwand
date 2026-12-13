mod ahead;
mod asked;
mod filmed;
mod own;
mod reel;
mod versus;
mod wall;

pub use asked::{ListenRows, Rehearsal, Trace};
pub(crate) use filmed::Filmed;
pub use filmed::Films;
pub use own::OwnSound;
pub use versus::split;

pub use wall::{local_wall, on_today};

use super::SceneAssets;
use super::scripted::Scripted;
use crate::{RenderError, Renderer};
use image::RgbaImage;
use reiwand_audio::Played;
use reiwand_scene::{PointerState, Quality, Runtime, Scene, Values};
use std::sync::Arc;

#[derive(Debug)]
pub struct Reel {
    pub frames: Vec<RgbaImage>,
    pub quality: Quality,
    pub render_size: (u32, u32),
    pub fps: u32,
    pub left_out: Vec<String>,
    pub console: Vec<String>,
    pub stopped: Vec<String>,
    pub stages: Vec<super::LayerStage>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Versus {
    pub quality: Option<Quality>,
    pub without_bloom: bool,
    pub split: f32,
}

pub type Opened = (Scene, SceneAssets, Values);

impl Renderer {
    pub fn rehearse(
        &self,
        scene: &Scene,
        assets: &SceneAssets,
        props: &Values,
        wanted: &Rehearsal,
    ) -> Result<Reel, RenderError> {
        let quality = wanted.level();
        let [w, h] = scene.canvas.size.map(|v| v.max(1) as f32);
        let scale = (wanted.edge.max(16) as f32 / w.max(h)).min(1.0);
        let canvas = ((w * scale).round().max(1.0) as u32, (h * scale).round().max(1.0) as u32);
        let size = wanted.screen.unwrap_or(canvas);
        let mut runtime = Runtime::new(Arc::new(scene.clone()), props.clone());
        assets.sheets.iter().for_each(|(id, d)| runtime.set_sheet(id, d.clone()));
        runtime.set_battery(wanted.battery);
        runtime.set_reduced_motion(wanted.calm);
        runtime.set_quality(quality);
        runtime.set_wall(wanted.wall + wanted.moment(0) - wanted.moment(wanted.ahead()));
        runtime.set_language(&wanted.lang);
        let mut sung = wanted.own.as_ref().map(|own| own::Sung::start(scene, own, &mut runtime));
        let mut films = Filmed::start(scene, assets, &mut runtime);
        let ahead = wanted.ahead();
        if ahead == 0 {
            runtime.seek(wanted.start());
        }
        if let Some(media) = &wanted.media {
            let _ = runtime.set_media(media.clone());
        }
        let mut scripts =
            Scripted::start(scene, assets, &runtime, (&wanted.lang, wanted.script_host.as_ref()));
        let mut view = self.scene_view(scene, assets, runtime.props())?;
        view.set_gpu_particles(self, false);
        view.set_birth_inputs(wanted.births.clone());
        runtime.set_magnify(view.magnify(size));
        let shown = |view: [f32; 4]| (view, [size.0, size.1], wanted.rate(), quality as u8);
        let (step, mut pointer) = (1.0 / f64::from(wanted.rate()), PointerState::default());
        let (mut frames, mut inner, mut stages) = (Vec::new(), size, Vec::new());
        let track = wanted.audio.clone().or_else(|| sung.as_ref().map(|_| own::silence()));
        let mut heard = track.map(|track| Played::new(track, wanted.moment(0), step));
        for n in 0..ahead + wanted.frames.max(1) {
            let i = n.saturating_sub(ahead);
            runtime.set_wall(wanted.wall + wanted.moment(n) - wanted.moment(ahead));
            if n > 0 {
                runtime.advance(wanted.moment(n) - wanted.moment(n - 1));
                if let Some(media) = wanted.media.as_ref().filter(|_| i > 0) {
                    let _ = runtime.set_media(media.at(i as f64 * step));
                }
            }
            if let Some(heard) = heard.as_mut().map(|h| h.at(wanted.moment(n)))
                && runtime.uses().audio
            {
                runtime.set_audio(heard.clone());
            }
            wanted.give_heard(&mut runtime, n);
            let (pos, buttons) = wanted.pointer_at(i);
            let placed = view.placed(size);
            pointer = pointer.follow(pos.map(|q| placed.map_or(q, |p| p.0.at(q))), buttons, step as f32);
            runtime.set_pointer(pointer);
            inner = view.inner(self, placed.map_or(size, |p| p.1), quality);
            if wanted.pointer.is_some() {
                runtime.point(view.hitboxes(), view.view(size), &[], (true, true));
            }
            if let Some(scripts) = scripts.as_mut() {
                let at = shown(view.view(inner));
                if n == 0 {
                    scripts.warm(&mut runtime, at);
                }
                scripts.step(&mut runtime, at);
            }
            let frame = runtime.frame(view.view(inner), quality);
            let tapped = wanted.stages.as_ref().filter(|s| n == ahead + s.frame.saturating_sub(1));
            view.tap(tapped.map(|s| s.layer.as_str()));
            films.update(self, scene, assets, &runtime);
            let image = self.render_scene(&mut view, &runtime, &frame, inner, quality, &films.videos())?;
            match n >= ahead {
                true => {
                    frames.push(self.read_scene(image, size, placed.map(|p| (p.0, frame.background.0)))?);
                    if tapped.is_some() {
                        stages = self.tapped(&mut view)?;
                    }
                }
                false => self.ahead_done()?,
            }
            if let (Some(sung), Some(heard)) = (sung.as_mut(), heard.as_mut()) {
                sung.play(&runtime, wanted.moment(n + 1), heard);
            }
        }
        let (console, stopped) = scripts.map(|s| (s.console.clone(), s.stopped.clone())).unwrap_or_default();
        Ok(Reel {
            frames,
            quality,
            render_size: inner,
            fps: wanted.rate(),
            left_out: view.left_out().into_iter().chain(films.notes()).collect(),
            console,
            stopped,
            stages,
        })
    }
}
