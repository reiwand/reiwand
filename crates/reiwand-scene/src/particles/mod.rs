mod aim;
mod axis;
mod bake;
mod birth;
mod births;
mod born;
mod bound;
mod budget;
mod census;
mod checks;
mod children;
mod cloud;
mod collide;
mod contact;
mod control;
mod drawn;
mod drive;
mod emit;
mod fbm;
mod feed;
mod field;
mod fit;
mod flock;
mod forces;
mod hatch;
mod instance;
mod kept;
mod lend;
mod lineage;
mod live;
mod look;
mod motion;
mod ops;
mod pace;
mod pack;
mod paths;
mod phase;
mod place;
mod plan;
mod points;
mod pulls;
mod rules;
mod school;
mod seed;
mod shapes;
mod simplex;
mod sow;
mod spawn;
mod spread;
mod stack;
mod starts;
mod steer;
mod strand;
mod strokes;
mod swarm;
mod sweeps;
mod tether;
mod tilt;
mod tone;
mod tune;
mod unclamped;
mod wall;
mod walls;
mod warmth;
mod wave;
mod written;

pub use axis::{ring_point, toward_axis};
pub use bake::{Bake, CPU_PARTICLES, MAX_POINTS, MAX_TRAIL};
pub use birth::{fractal, particle_salt, remapped, swirl, turbulent_ray};
pub use births::{BIRTH_WIDTH, BirthSource, Births, BirthsEnd, Drawer, MAX_BIRTHS, MAX_SCENE_BIRTHS};
pub use budget::{CPU_BOIDS, MAX_BOIDS, MAX_LONG, MAX_ROPE, cells};
pub use census::{Census, mark, seen};
pub use children::{Child, Inheritable, MAX_CHILDREN, MAX_EACH_BIRTHS, MAX_PREWARM_EACH, Moment};
pub use cloud::{Cloud, Particle};
pub use collide::{Collider, Surface};
pub use control::{ControlPoint, DepthDrag, DragLaw, Handle, MAX_CONTROL, Periodic, Perspective, Placement};
pub use emit::{Burst, Cue, Emitter, Follow, Init, MAX_BURSTS, MAX_STOPS};
pub use fbm::{fbm, gradient, hash, noise1};
pub use feed::MAX_EMIT;
pub use field::{MAX_FIELD, field as distance_field};
pub(crate) use flock::flock_of;
pub use flock::{Flock, MAX_DEPTH, MAX_PARTS, Part, flocks};
pub use forces::{Falloff, Force, Target};
pub use instance::{Instance, Tunable};
pub use kept::Kept;
pub use live::{alive, lives};
pub use look::{Frames, MAX_SHIFT, Refract, RefractColor, Render, SystemBlend};
pub use ops::{FULL_WINDOW, Operator, Ramp};
pub use pack::{EVENT, MAX_HATCH, PARTICLE_EVENTS, Sim};
pub use paths::{taper, turn};
pub use place::{Refresh, Source};
pub(crate) use plan::plan;
pub use seed::{
    Carry, Hsv, MAX_PALETTE, MAX_REMAPS, OffsetNoise, Palette, REMAP_INPUTS, Remap, RemapOp, RemapOutput,
    Turbulent, Wave,
};
pub use shapes::{Area, EmitShape};
pub use simplex::{SIMPLEX_PERIOD, simplex, simplex_field};
pub use sow::{input as remap_input, table as remap_table};
pub use spread::{Num, Spread};
pub use stack::{Stack, bin, largest, stacked};
pub use steer::{
    Base, Boids, Interval, KeepBetween, KeepDistance, NoiseClock, NoiseField, Oscillate, OscillateNumber,
    OscillateRandom, OscillateY, Ring, SampleDepth, SampleY, SlowNear, SwayFrom, Wobble,
};
pub use strand::{ROPE_POINTS, Strand, strung};
pub use strokes::{Orient, Rope, Stretch, StretchAnchor, StretchDepth, StretchMode, Trail};
pub use swarm::{Play, STEP, SUBSTEPS, Swarm, WARM, WARM_WORK};
pub use sweeps::{Around, Between, Bow, Sweep, Taper};
pub use tilt::Tilt;
pub(crate) use tune::tuned;
pub use wall::Wall;
pub use warmth::FirstStep;

use reiwand_core::explicit::block;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const MAX_EMITTERS: usize = 4;
pub const MAX_FORCES: usize = 8;
pub const MAX_COLLIDERS: usize = 4;
pub const MAX_CURVE: usize = 64;
pub const MAX_PREWARM: f32 = 10.0;
pub const MAX_RATE: f32 = 1e5;
pub const MAX_EMITTERS2: usize = 8;
pub const MAX_FORCES2: usize = 16;
pub const MAX_COLLIDERS2: usize = 8;
pub const MAX_PREWARM2: f32 = 30.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct System {
    pub capacity: u32,
    pub seed: u64,
    pub prewarm: f32,
    pub first_step: FirstStep,
    pub drag_law: DragLaw,
    pub emitters: Vec<Emitter>,
    pub init: Init,
    pub forces: Vec<Operator>,
    pub collide: Vec<Collider>,
    pub render: Render,
    pub space: Placement,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "block")]
    #[schemars(extend("x-null" = true, "x-block" = true))]
    pub perspective: Option<Perspective>,
    pub points: Vec<ControlPoint>,
    pub children: Vec<Child>,
    pub lock: Vec<Tunable>,
}

impl System {
    pub fn listens(&self) -> (bool, bool, bool) {
        let cue = |c| self.emitters.iter().any(|e| e.bursts.iter().any(|b| b.on == Some(c)));
        let pointer = cue(Cue::Click) || self.targets().any(|t| matches!(t, Target::Follow(_)));
        let pointer = pointer || self.emitters.iter().any(|e| e.follow.is_some());
        let pointer = pointer || self.points.iter().any(|p| p.follow.is_some());
        let gated = self.emitters.iter().any(|e| e.audio_gate);
        let heard = self.init.turbulent.is_some_and(|t| t.audio.is_some());
        let remaps = self.init.remap.iter().chain(self.forces.iter().filter_map(|f| match &f.force {
            Force::Remap(r) => Some(r),
            _ => None,
        }));
        let remaps: Vec<&str> = remaps.map(|r| r.input.as_str()).collect();
        let audio = gated || heard || remaps.iter().any(|i| i.starts_with("audio:"));
        let pointer = pointer || remaps.iter().any(|i| i.starts_with("cursor:"));
        (cue(Cue::Beat) || audio, pointer, cue(Cue::Click))
    }

    pub fn targets(&self) -> impl Iterator<Item = &Target> {
        let forces = self.forces.iter().flat_map(|f| match &f.force {
            Force::Attractor { target: t, .. }
            | Force::Vortex { center: t, .. }
            | Force::Orbit { center: t, .. }
            | Force::SlowNear(SlowNear { target: t, .. })
            | Force::KeepDistance(KeepDistance { target: t, .. }) => vec![t],
            Force::KeepBetween(k) => vec![&k.from, &k.to],
            _ => vec![],
        });
        let shapes = self.emitters.iter().flat_map(|e| match &e.shape {
            EmitShape::Around(a) => a.at.iter().collect(),
            EmitShape::Between(b) => vec![&b.from, &b.to],
            _ => vec![],
        });
        forces.chain(shapes).chain(self.init.inherit.iter().map(|c| &c.from))
    }

    pub fn cover(&self, canvas: [u32; 2]) -> f32 {
        let peak = self.render.size_over_life.iter().map(|k| k[1]).fold(0.0, f32::max);
        let peak = if self.render.size_over_life.is_empty() { 1.0 } else { peak };
        let side = (self.init.size[0] + self.init.size[1]) / 2.0 * peak;
        side * side * self.render.fill() / (canvas[0] as f32 * canvas[1] as f32).max(1.0)
    }
}
