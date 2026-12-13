use reiwand_scene::*;
use serde_json::{Value as Json, json};
use std::collections::BTreeMap;

mod fields;
mod schema;

const FULL: &str = include_str!("../full.json");
const SAMPLE: &str = include_str!("../sample.json");

const EXPECTED: [&str; 35] = [
    "ambient_light",
    "animated_textures",
    "audio_ranges",
    "audio_response",
    "blend_modes",
    "bloom",
    "camera",
    "capture",
    "clock_dates",
    "clock_values",
    "custom_effects",
    "fonts",
    "hdr",
    "keep_frame",
    "layer_color",
    "layer_playback",
    "layer_textures",
    "light_textures",
    "lighting2d",
    "lights",
    "mask_strength",
    "parallax",
    "parent",
    "relative_values",
    "shaping",
    "tangents",
    "text_languages",
    "text_layout",
    "text_styles",
    "texture_options",
    "tilt",
    "timeline_events",
    "tracks",
    "video_textures",
    "volumetric_lights",
];

fn full() -> Scene {
    Scene::load(&reiwand_fill::whole(FULL), &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"))
}
