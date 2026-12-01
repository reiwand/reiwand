use super::{AudioChannel, AudioKind, AudioUnit, Band, Binding, Reference};
use crate::Issue;
use crate::input::{AudioFrame, BANDS, Usual, read};
use reiwand_core::explicit::block;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const MAX_LISTENS: usize = 2;
pub const MAX_SCRIPT_LISTENS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ListenAnalysis {
    Bands,
    Blocks,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Listen {
    pub kind: AudioKind,
    pub unit: AudioUnit,
    #[schemars(extend("x-unit" = "s", "x-range" = [0.05, 60]))]
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub window: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub reference: Option<Reference>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub hold_silence: Option<bool>,
}

impl Listen {
    pub fn binding(&self) -> Binding<()> {
        Binding {
            kind: Some(self.kind),
            unit: Some(self.unit),
            window: self.window,
            reference: self.reference,
            hold_silence: self.hold_silence,
            ..Binding::default()
        }
    }

    pub fn surging(&self) -> bool {
        self.kind == AudioKind::Surge
    }

    pub fn bands(&self, audio: &AudioFrame, usual: Option<&Usual>) -> [f32; BANDS] {
        let b = self.binding();
        std::array::from_fn(|i| read(audio, usual, &b, Band::Index(i as u32)))
    }

    pub fn problems(&self, path: &str) -> Vec<Issue> {
        let extras = [("window", self.window.is_some()), ("reference", self.reference.is_some())];
        let extras = extras.into_iter().chain([("hold_silence", self.hold_silence.is_some())]);
        let mut found = Vec::new();
        for (name, given) in extras {
            match (self.surging(), given) {
                (true, false) => found.push(Issue::Required(format!("{path}/{name}"))),
                (false, true) => found.push(Issue::Type(format!("{path}/{name}"))),
                _ => {}
            }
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
    pub analysis: ListenAnalysis,
    #[schemars(extend("x-unit" = "s", "x-range" = [0.05, 60]))]
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub window: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub reference: Option<Reference>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub hold_silence: Option<bool>,
}

impl SceneListen {
    pub fn listen(&self) -> Listen {
        let (kind, unit, window, reference, hold_silence) =
            (self.kind, self.unit, self.window, self.reference, self.hold_silence);
        Listen { kind, unit, window, reference, hold_silence }
    }

    pub fn binding(&self) -> Binding<()> {
        Binding { channel: Some(self.channel), ..self.listen().binding() }
    }

    pub fn surging(&self) -> bool {
        self.kind == AudioKind::Surge
    }

    pub fn bands(&self, audio: &AudioFrame, usual: Option<&Usual>) -> [f32; BANDS] {
        let [left, right] = audio.blocks;
        match (self.analysis, self.channel) {
            (ListenAnalysis::Blocks, AudioChannel::Left) => left,
            (ListenAnalysis::Blocks, AudioChannel::Right) => right,
            (ListenAnalysis::Blocks, AudioChannel::Average) => [0.0; BANDS],
            (ListenAnalysis::Bands, _) => {
                let b = self.binding();
                std::array::from_fn(|i| read(audio, usual, &b, Band::Index(i as u32)))
            }
        }
    }

    pub fn problems(&self, path: &str) -> Vec<Issue> {
        let mut found = self.listen().problems(path);
        if self.analysis == ListenAnalysis::Blocks {
            let wrong =
                [("kind", self.kind != AudioKind::Absolute), ("unit", self.unit != AudioUnit::Amplitude)];
            found.extend(
                wrong.into_iter().filter(|(_, w)| *w).map(|(f, _)| Issue::Type(format!("{path}/{f}"))),
            );
            if self.channel == AudioChannel::Average {
                found.push(Issue::OneSide(format!("{path}/channel")));
            }
        }
        found
    }
}
