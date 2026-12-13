use crate::told::told;
use anyhow::Result;

pub(super) const AUDIO: &str = "Sound file (WAV, FLAC, Ogg, MP3 or the sound of a video) that the scene hears as if it played from second 0 of the scene clock, with the analysis of the daemon; without it the scene hears silence";
pub(super) const SCENE_SOUND: &str = "Also hear the sound layers of the scene itself, mixed as they would sound with the sound of scenes on at full volume (volume, pan, loops, lists, pauses and triggers applied); it starts at second 0, so with --time it needs --simulate";

pub(super) fn fits(scene_sound: bool, simulate: bool, time: f64) -> Result<()> {
    anyhow::ensure!(
        !scene_sound || simulate || time == 0.0,
        told("--scene-sound starts at second 0: add --simulate to --time")
    );
    Ok(())
}
