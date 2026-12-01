use reiwand_core::explicit::{read, untagged};
use schemars::JsonSchema;
use serde::de::Error as _;
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

pub const MAX_BIRTHS: usize = 16_384;
pub const MAX_SCENE_BIRTHS: usize = 65_536;
pub const BIRTH_WIDTH: usize = 18;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BirthsEnd {
    Stop,
    Repeat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Drawer {
    Engine,
}

#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum BirthSource {
    Drawer(Drawer),
    Table(Box<Births>),
}

impl BirthSource {
    pub fn table(&self) -> Option<&Births> {
        match self {
            Self::Table(t) => Some(t.as_ref()),
            Self::Drawer(_) => None,
        }
    }
}

impl<'de> Deserialize<'de> for BirthSource {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match Json::deserialize(d)? {
            Json::Object(map) => untagged(Json::Object(map), &[(&["time"], &|v| read("", v))])
                .map(|t| Self::Table(Box::new(t)))
                .map_err(|e| D::Error::custom(e.to_string())),
            other => serde_json::from_value(other).map(Self::Drawer).map_err(D::Error::custom),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Births {
    pub end: BirthsEnd,
    #[schemars(extend("x-unit" = "s"))]
    pub period: f32,
    #[schemars(extend("x-unit" = "s"))]
    pub time: Vec<f32>,
    #[schemars(extend("x-unit" = "px"))]
    pub offset: Vec<[f32; 2]>,
    #[schemars(extend("x-unit" = "px/s"))]
    pub velocity: Vec<[f32; 2]>,
    #[schemars(extend("x-unit" = "px"))]
    pub size: Vec<f32>,
    #[schemars(extend("x-unit" = "s"))]
    pub life: Vec<f32>,
    #[schemars(extend("x-unit" = "deg"))]
    pub rotation: Vec<f32>,
    #[schemars(extend("x-unit" = "deg/s"))]
    pub spin: Vec<f32>,
    pub frame: Vec<f32>,
    pub color: Vec<[f32; 3]>,
    pub alpha: Vec<f32>,
    pub random: Vec<f32>,
    #[schemars(extend("x-unit" = "px"))]
    pub depth: Vec<f32>,
    #[schemars(extend("x-unit" = "px/s"))]
    pub depth_speed: Vec<f32>,
}

impl Births {
    pub fn len(&self) -> usize {
        self.time.len()
    }

    pub fn is_empty(&self) -> bool {
        self.time.is_empty()
    }

    pub fn lengths(&self) -> [(&'static str, usize); 13] {
        [
            ("offset", self.offset.len()),
            ("velocity", self.velocity.len()),
            ("size", self.size.len()),
            ("life", self.life.len()),
            ("rotation", self.rotation.len()),
            ("spin", self.spin.len()),
            ("frame", self.frame.len()),
            ("color", self.color.len()),
            ("alpha", self.alpha.len()),
            ("random", self.random.len()),
            ("depth", self.depth.len()),
            ("depth_speed", self.depth_speed.len()),
            ("time", self.time.len()),
        ]
    }

    pub fn at(&self, birth: u64) -> Option<f64> {
        let n = self.len() as u64;
        if n == 0 || (self.end == BirthsEnd::Stop && birth >= n) {
            return None;
        }
        let (pass, row) = (birth / n, (birth % n) as usize);
        Some(f64::from(self.time[row]) + pass as f64 * f64::from(self.period))
    }

    pub fn row(&self, k: usize) -> [f32; BIRTH_WIDTH] {
        let ([ox, oy], [vx, vy], [r, g, b]) = (self.offset[k], self.velocity[k], self.color[k]);
        [
            self.time[k],
            ox,
            oy,
            vx,
            vy,
            self.size[k],
            self.life[k],
            self.rotation[k],
            self.spin[k],
            self.frame[k],
            r,
            g,
            b,
            self.alpha[k],
            self.random[k],
            self.depth[k],
            self.depth_speed[k],
            0.0,
        ]
    }

    pub fn packed(&self) -> Vec<f32> {
        (0..self.len()).flat_map(|k| self.row(k)).collect()
    }
}
