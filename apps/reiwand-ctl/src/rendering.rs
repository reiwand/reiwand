use crate::told::{fill, told};
use anyhow::{Context, Result};
use clap::Subcommand;
use reiwand_editor::rehearsal::{Beside, RenderInputs};
use reiwand_render::{Rehearsal, Versus};
use reiwand_scene::Quality;
use std::path::PathBuf;

mod heard;
mod parsed;

use parsed::{fraction, pointer, screen_size};

const SIMULATE: &str = "Play the scene from second 0 up to --time at the frame step of --fps, particles and all, as it plays live, instead of seeking there; deterministic with a fixed clock.seed, at most 600 seconds";
const TARGET: &str = "Scene folder (manifest.json, scene.json and the assets), or a web package: its folder or the built .wpak, drawn on a frame clock";
const OUT: &str = "Picture file (.png, .jpg, .webp or .avif), an animated .gif, or with --frames the first of an image sequence named NAME-0001.EXT";

#[derive(Subcommand, Debug)]
pub enum Rendering {
    #[command(
        about = "Render the scene to a picture, an animated picture or an image sequence as the daemon would at a level, without a desktop"
    )]
    Render {
        #[arg(help = TARGET)]
        dir: PathBuf,
        #[arg(short, long, help = OUT)]
        out: PathBuf,
        #[arg(long, default_value_t = 0.0, value_parser = crate::spanning::second, help = "Second of the scene clock of the first frame")]
        time: f64,
        #[arg(long, help = SIMULATE)]
        simulate: bool,
        #[arg(long, value_name = "TIME", value_parser = crate::wallclock::parse, help = "Wall clock the scene and its scripts see, as HH:MM[:SS] today or YYYY-MM-DD HH:MM[:SS]; the clock of this computer when omitted, so pass it to get the same picture every time")]
        time_of_day: Option<f64>,
        #[arg(long, value_name = "FILE", help = crate::media::MEDIA)]
        media: Option<PathBuf>,
        #[arg(long, value_name = "FILE", help = heard::AUDIO)]
        audio: Option<PathBuf>,
        #[arg(long, help = heard::SCENE_SOUND)]
        scene_sound: bool,
        #[arg(long, default_value = "q3", value_parser = ["q0", "q1", "q2", "q3"], help = "Highest quality level")]
        quality: String,
        #[arg(long, help = "Render as on battery: a lower level and at most 60 frames a second")]
        battery: bool,
        #[arg(long, help = "Render with reduced motion")]
        calm: bool,
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=600), help = "Number of frames; more than one makes a clip")]
        frames: u32,
        #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u32).range(1..=240), help = "Frames a second of the clip")]
        fps: u32,
        #[arg(long, default_value_t = 1280, value_parser = clap::value_parser!(u32).range(16..=4096), help = "Longest side of the picture in pixels")]
        size: u32,
        #[arg(long, value_name = "WIDTHxHEIGHT", value_parser = screen_size, conflicts_with = "size", help = "Draw as the daemon would on a screen of this size in pixels, with the fit of the canvas; the picture has exactly this size and --size does not apply")]
        screen: Option<(u32, u32)>,
        #[arg(long, value_name = "X,Y[:X,Y]", value_parser = pointer, help = "Make-believe pointer at these fractions of the canvas, moving to the second pair over the clip")]
        pointer: Option<([f32; 2], [f32; 2])>,
        #[arg(long, requires = "pointer", help = "Press the pointer over the middle of the clip")]
        click: bool,
        #[arg(
            long,
            value_name = "LANGUAGE",
            help = "Language the texts and the scripts see, such as es or pt-BR; the default language of the package when omitted"
        )]
        language: Option<String>,
        #[arg(long, value_parser = ["q0", "q1", "q2", "q3"], help = "Show the right part at this level instead of the left one's")]
        against: Option<String>,
        #[arg(long, help = "Show the right part without the glow of the canvas")]
        without_bloom: bool,
        #[arg(long, default_value_t = 0.5, value_parser = fraction, help = "Where the left part ends, from 0 to 1, with --against or --without-bloom")]
        split: f32,
        #[arg(long, value_name = "FILE", help = crate::particle_trace::HELP)]
        particle_trace: Option<PathBuf>,
        #[arg(long, value_name = "LAYER", help = crate::stages::STAGES)]
        stages: Option<String>,
        #[arg(long, value_name = "FRAME", default_value_t = 1, requires = "stages", value_parser = clap::value_parser!(u32).range(1..=600), help = crate::stages::FRAME)]
        stages_frame: u32,
    },
}

fn level(text: &str) -> Result<Quality> {
    Ok(serde_json::from_value(serde_json::json!(text))?)
}

pub fn run(command: Rendering) -> Result<()> {
    let Rendering::Render {
        dir,
        out,
        time,
        simulate,
        time_of_day,
        media,
        audio,
        scene_sound,
        quality,
        battery,
        calm,
        frames,
        fps,
        size,
        screen,
        pointer,
        click,
        language,
        against,
        without_bloom,
        split,
        particle_trace,
        stages,
        stages_frame,
    } = command;
    if simulate && time > Rehearsal::MAX_SIMULATE {
        anyhow::bail!(fill(told("--simulate plays at most %1 seconds"), &[&Rehearsal::MAX_SIMULATE]));
    }
    anyhow::ensure!(
        stages_frame <= frames,
        fill(told("--stages-frame is past the last of %1 frames"), &[&frames])
    );
    heard::fits(scene_sound, simulate, time)?;
    if let Some(wpak) = crate::webrender::package(&dir)? {
        let (trace, staged) = (particle_trace.is_some(), stages.is_some());
        let unused = [
            media.is_some(),
            audio.is_some(),
            scene_sound,
            battery,
            calm,
            against.is_some(),
            without_bloom,
            trace,
            staged,
        ];
        let asked = crate::webrender::Asked {
            out,
            time,
            wall: time_of_day.unwrap_or_else(reiwand_render::local_wall),
            frames,
            fps,
            size: screen.unwrap_or((size, (size * 9 / 16).max(16))),
            pointer: pointer.map(|(from, to)| (from, to, click)),
            language,
            quality: level(&quality)?,
        };
        return crate::webrender::run(&dir, &wpak, &asked, unused);
    }
    let inputs = RenderInputs {
        dir,
        time,
        simulate,
        frames,
        fps,
        size,
        screen,
        pointer,
        click,
        audio,
        scene_sound,
        media,
        wall: time_of_day,
        seed: None,
        quality: level(&quality)?,
        battery,
        calm,
        language,
        births: Default::default(),
        heard: Vec::new(),
    };
    let versus = (against.is_some() || without_bloom).then_some(Versus {
        quality: against.as_deref().map(level).transpose()?,
        without_bloom,
        split,
    });
    let staged = stages.clone().map(|layer| reiwand_render::Stages { layer, frame: stages_frame as usize });
    let beside = Beside { versus, stages: staged };
    let ahead = |n: usize| eprintln!("{}", fill(told("playing %1 frames before the first one"), &[&n]));
    let draw = || reiwand_editor::rehearsal::render_beside(&inputs, &beside, ahead);
    let reel = crate::particle_trace::traced(particle_trace.as_deref(), draw)?;
    let written = reel.write(&out).with_context(|| fill(told("cannot write %1"), &[&out.display()]))?;
    let staged =
        stages.map(|l| crate::stages::write(&out, &l, &reel.stages)).transpose()?.unwrap_or_default();
    written.iter().chain(&staged).for_each(|p: &PathBuf| println!("{}", p.display()));
    reel.left_out.iter().for_each(|l| eprintln!("{l}"));
    reel.console.iter().for_each(|l| eprintln!("{}", fill(told("script: %1"), &[&l])));
    reel.stopped.iter().for_each(|l| eprintln!("{}", fill(told("script stopped: %1"), &[&l])));
    Ok(())
}
