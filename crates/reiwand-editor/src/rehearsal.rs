use crate::Project;
use anyhow::Result;
use reiwand_render::{
    BirthsInput, ListenRows, Opened, Reel, Rehearsal, Renderer, SceneAssets, Stages, Trace, Versus,
};
use reiwand_scene::Quality;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct RenderInputs {
    pub dir: PathBuf,
    pub time: f64,
    pub simulate: bool,
    pub frames: u32,
    pub fps: u32,
    pub size: u32,
    pub screen: Option<(u32, u32)>,
    pub pointer: Option<([f32; 2], [f32; 2])>,
    pub click: bool,
    pub audio: Option<PathBuf>,
    pub scene_sound: bool,
    pub media: Option<PathBuf>,
    pub wall: Option<f64>,
    pub seed: Option<u64>,
    pub quality: Quality,
    pub battery: bool,
    pub calm: bool,
    pub language: Option<String>,
    pub births: BirthsInput,
    pub heard: Vec<ListenRows>,
}

#[derive(Debug, Clone, Default)]
pub struct Beside {
    pub versus: Option<Versus>,
    pub stages: Option<Stages>,
}

pub fn render(inputs: &RenderInputs) -> Result<Reel> {
    render_beside(inputs, &Beside::default(), |_| ())
}

pub fn render_beside(inputs: &RenderInputs, beside: &Beside, ahead: impl FnOnce(usize)) -> Result<Reel> {
    let project = Project::open(&inputs.dir)?;
    reiwand_render::set_step_budget(None);
    let renderer = Renderer::new()?;
    let played = inputs.media.as_ref().map(|file| crate::media::played(file, &project.dir)).transpose()?;
    let mut wanted = Rehearsal {
        quality: inputs.quality,
        battery: inputs.battery,
        calm: inputs.calm,
        edge: inputs.size,
        screen: inputs.screen,
        time: inputs.time,
        wall: inputs.wall.unwrap_or_else(reiwand_render::local_wall),
        script_host: None,
        media: played.as_ref().map(|p| p.state.clone()),
        audio: None,
        own: None,
        lang: crate::texts::preview_locale(&project.doc, inputs.language.as_deref().unwrap_or_default()),
        frames: inputs.frames as usize,
        fps: inputs.fps,
        pointer: inputs.pointer.map(|(from, to)| Trace { from, to, click: inputs.click }),
        simulate: inputs.simulate,
        stages: beside.stages.clone(),
        births: inputs.births.clone(),
        heard: inputs.heard.clone(),
    };
    if wanted.ahead() > 0 {
        ahead(wanted.ahead());
    }
    let end = wanted.start() + wanted.frames.saturating_sub(1) as f64 / f64::from(wanted.rate());
    if let Some(file) = &inputs.audio {
        let start = if wanted.simulate { 0.0 } else { wanted.start() };
        wanted.audio = Some(crate::media::sounded(file, (start, end))?);
    }
    if inputs.scene_sound {
        let (scene, _) = crate::reach::open(&project.doc, &project.dir, true)?;
        wanted.own = Some(crate::media::own(&project.dir, &scene, end)?);
    }
    let open = |bloom: bool| -> Result<Opened> {
        let (mut scene, props) = crate::reach::open(&project.doc, &project.dir, bloom)?;
        scene.clock.seed = inputs.seed.or(scene.clock.seed);
        let mut assets = SceneAssets::read(&scene, crate::reach::reader(&project.dir))
            .and_then(|a| a.with_scripts(&scene, crate::reach::reader(&project.dir)))
            .map_err(anyhow::Error::msg)?;
        if let Some(cover) = played.as_ref().and_then(|p| p.cover.as_ref()) {
            crate::media::dress(&mut assets, &scene, cover);
        }
        assets.films = Some(crate::reach::films(&project.dir));
        Ok((scene, assets, props))
    };
    let watch = reiwand_render::cut_stuck_builds(1);
    let reel = renderer.rehearse_versus(open, &wanted, beside.versus.as_ref());
    drop(watch);
    reel
}
