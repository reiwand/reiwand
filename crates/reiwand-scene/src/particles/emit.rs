use super::seed::{Carry, Hsv, OffsetNoise, Palette, Remap, Turbulent};
use super::{EmitShape, Periodic, Spread, Tilt};
use crate::Color;
use crate::value::Value;
use reiwand_core::explicit::{block, null};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const MAX_STOPS: usize = 8;
pub const MAX_BURSTS: usize = 8;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Emitter {
    pub shape: EmitShape,
    pub rate: Value<f32>,
    pub bursts: Vec<Burst>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub follow: Option<Follow>,
    pub inherit: f32,
    #[serde(deserialize_with = "null")]
    #[schemars(required, extend("x-null" = true))]
    #[schemars(extend("x-unit" = "s"))]
    pub duration: Option<f32>,
    #[schemars(extend("x-unit" = "s"))]
    pub delay: f32,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub periodic: Option<Periodic>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub max_per_step: Option<u32>,
    pub audio_gate: bool,
    pub births: super::BirthSource,
}

impl Emitter {
    pub fn table(&self) -> Option<&super::Births> {
        self.births.table()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Follow {
    Cursor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Cue {
    Beat,
    Click,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Burst {
    pub count: u32,
    #[serde(deserialize_with = "null")]
    #[schemars(required, extend("x-null" = true))]
    pub every: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub on: Option<Cue>,
    #[schemars(extend("x-unit" = "s"))]
    pub at: f32,
}

impl Burst {
    pub fn immediate(&self) -> bool {
        self.on.is_none() && self.every.is_none() && self.at <= 0.0
    }

    pub fn timed(&self) -> bool {
        self.on.is_none() && !self.immediate()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Init {
    pub life: Spread<f32>,
    pub speed: Spread<f32>,
    pub angle: Spread<f32>,
    pub size: Spread<f32>,
    pub rotation: Spread<f32>,
    pub spin: Spread<f32>,
    pub frame: Spread<f32>,
    pub color: Spread<Color>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    #[schemars(extend("x-range" = [0, 1]))]
    pub alpha: Option<Spread<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub hsv: Option<Hsv>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub palette: Option<Palette>,
    pub gradient: Vec<(f32, Color)>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    #[schemars(extend("x-unit" = "px/s"))]
    pub velocity: Option<Spread<[f32; 2]>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    #[schemars(extend("x-unit" = "px/s"))]
    pub radial: Option<Spread<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub inherit: Option<Carry>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub turbulent: Option<Turbulent>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub offset_noise: Option<OffsetNoise>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    #[schemars(extend("x-unit" = "px"))]
    pub depth: Option<Spread<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    #[schemars(extend("x-unit" = "px/s"))]
    pub depth_speed: Option<Spread<f32>>,
    pub tilt: Tilt,
    pub remap: Vec<Remap>,
}
