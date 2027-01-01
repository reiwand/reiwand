use reiwand_core::explicit::null;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TrailLook {
    Kept,
    Present,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Trail {
    pub length: u32,
    pub width: f32,
    #[serde(deserialize_with = "null")]
    #[schemars(required, extend("x-null" = true))]
    pub segments: Option<u32>,
    #[schemars(extend("x-range" = [0, 7]))]
    pub subdivide: u32,
    pub uv_scale: f32,
    pub uv_scroll: f32,
    pub textured: bool,
    pub look: TrailLook,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StretchMode {
    Add,
    Relative,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stretch {
    pub mode: StretchMode,
    pub time: f32,
    pub min: f32,
    pub max: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RopeUv {
    Order,
    Life,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BySize {
    #[schemars(extend("x-range" = [0, 100]))]
    pub by_size: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged, expecting = "a rope width is a number of pixels or { \"by_size\": number }")]
pub enum RopeWidth {
    Pixels(f32),
    Sized(BySize),
}

impl RopeWidth {
    pub fn sized(&self) -> bool {
        matches!(self, RopeWidth::Sized(_))
    }

    pub fn amount(&self) -> f32 {
        match self {
            RopeWidth::Pixels(v) | RopeWidth::Sized(BySize { by_size: v }) => *v,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rope {
    #[schemars(extend("x-range" = [0, 7]))]
    pub subdivide: u32,
    #[schemars(extend("x-unit" = "px"))]
    pub width: RopeWidth,
    pub uv_scale: f32,
    pub uv_scroll: f32,
    pub smooth: bool,
    pub uv_by: RopeUv,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Orient {
    Screen,
    Velocity,
    Fixed,
}
