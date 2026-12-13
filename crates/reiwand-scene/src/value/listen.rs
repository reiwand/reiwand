use super::{AudioChannel, AudioKind, AudioUnit, Band, Binding};
use crate::Issue;
use crate::input::{AudioFrame, BANDS, Usual, read};
use reiwand_core::explicit::block;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const MAX_LISTENS: usize = 2;
pub const MAX_SCRIPT_LISTENS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Listen {
    pub kind: AudioKind,
    pub unit: AudioUnit,
    #[schemars(extend("x-unit" = "s", "x-range" = [0.05, 60]))]
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub window: Option<f32>,
}

impl Listen {
    pub fn binding(&self) -> Binding<()> {
        Binding { kind: Some(self.kind), unit: Some(self.unit), window: self.window, ..Binding::default() }
    }

    pub fn surging(&self) -> bool {
        self.kind == AudioKind::Surge
    }

    pub fn bands(&self, audio: &AudioFrame, usual: Option<&Usual>) -> [f32; BANDS] {
        let b = self.binding();
        std::array::from_fn(|i| read(audio, usual, &b, Band::Index(i as u32)))
    }

    pub fn problems(&self, path: &str) -> Vec<Issue> {
        let mut found = Vec::new();
        match (self.surging(), self.window.is_some()) {
            (true, false) => found.push(Issue::Required(format!("{path}/window"))),
            (false, true) => found.push(Issue::Type(format!("{path}/window"))),
            _ => {}
        }
        if let Some(w) = self.window.filter(|w| !(0.05..=60.0).contains(w)) {
            found.push(Issue::Range { path: format!("{path}/window"), value: w, min: 0.05, max: 60.0 });
        }
        found
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SceneListen {
    pub kind: AudioKind,
    pub unit: AudioUnit,
    pub channel: AudioChannel,
    #[schemars(extend("x-unit" = "s", "x-range" = [0.05, 60]))]
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub window: Option<f32>,
}

impl SceneListen {
    pub fn listen(&self) -> Listen {
        Listen { kind: self.kind, unit: self.unit, window: self.window }
    }

    pub fn binding(&self) -> Binding<()> {
        Binding { channel: Some(self.channel), ..self.listen().binding() }
    }

    pub fn surging(&self) -> bool {
        self.kind == AudioKind::Surge
    }

    pub fn bands(&self, audio: &AudioFrame, usual: Option<&Usual>) -> [f32; BANDS] {
        let b = self.binding();
        std::array::from_fn(|i| read(audio, usual, &b, Band::Index(i as u32)))
    }

    pub fn problems(&self, path: &str) -> Vec<Issue> {
        self.listen().problems(path)
    }
}
