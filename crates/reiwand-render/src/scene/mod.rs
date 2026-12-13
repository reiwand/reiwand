mod build;
mod builders;
mod capture;
mod chains;
mod clock;
mod crop;
mod damage;
mod device;
mod draw;
mod dropped;
mod effects;
mod encode;
mod fed;
mod field;
mod flight;
mod fused;
mod gather;
mod held;
mod hits;
mod inked;
mod item;
mod lamps;
mod leveled;
mod limit;
mod load;
mod make;
mod map;
mod mips;
pub(crate) mod molds;
mod own;
mod packages;
mod paint;
mod pipes;
mod pixels;
mod placed;
mod pool;
mod poster;
mod probe;
pub(crate) mod profile;
mod rasters;
mod ready;
mod region;
mod rehearse;
mod render;
mod sampling;
mod scripted;
mod sharp;
mod sheet;
mod shown;
mod sized;
pub(crate) mod skins;
pub(crate) mod solids;
mod sources;
#[cfg(feature = "stall")]
pub(crate) mod stall;
mod state;
#[cfg(test)]
mod steady;
mod stops;
mod straight;
mod strip;
pub(crate) mod swarm;
mod tap;
mod timed;
mod under;
mod uploads;
mod view;
mod warm;
use crate::texture::GpuImage;
pub use builders::{Watch, cut_stuck_builds, finish_builds, finish_gpu, stop_builds};
pub use clock::{Stamping, set_gpu_budget};
pub use flight::drawn_effects;
pub(crate) use flight::hanging;
pub use flight::stuck_builds;
pub(crate) use leveled::held as held_levels;
pub use leveled::own_levels;
pub use packages::{MAX_SCENE_BUILD, build_timeout, set_build_timeout};
pub(crate) use pipes::Pipes;
use pipes::{Mode, Shader};
pub use pixels::Pixels;
use pool::Tex;
pub use profile::{profiled_passes, reset_profiled_passes};
pub use rehearse::{
    Films, ListenRows, Opened, OwnSound, Reel, Rehearsal, Trace, Versus, local_wall, on_today, split,
};
use reiwand_scene::Lut;
pub use reiwand_type::{MAX_FONT, font};
pub(crate) use sampling::layout;
pub use scripted::{ScriptHost, serve_script_host};
use std::{collections::HashMap, sync::Arc};
pub use stops::{retry_effects, stop_effects};
pub use strip::{MOST as RGB_MOST, lit};
use swarm::Pass;
pub use tap::{LayerStage, Stages};
pub(crate) use uploads::Uploads;
pub use view::SceneView;

const TEXT_FRAMES: u64 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Src {
    Pool(usize),
    Ext(usize),
    Cache(usize),
    White,
    Clear,
    Canvas,
    State(usize, usize),
    Lut(usize),
    Void,
}

#[derive(Clone, Copy)]
pub(crate) enum Op {
    Clear(Src, [f64; 4]),
    Copy { from: Src, to: Src, origin: [u32; 2], size: (u32, u32), at: [u32; 2] },
    Draw { target: Src, entry: &'static str, mode: Mode, slot: u32, tex: [Src; 3] },
    Lit { target: Src, entry: &'static str, mode: Mode, slot: u32, tex: [Src; 3], maps: [Src; 8] },
    Effect(Fill),
    Particles { target: Src, system: usize, slot: u32, mode: Mode, timed: u64, pass: Pass, cast: [Src; 4] },
    Read { from: Src, map: usize, size: (u32, u32) },
    Strip { from: Src },
    Skin { k: u32 },
}

#[derive(Clone, Copy)]
pub(crate) struct Fill {
    pub(crate) target: Src,
    pub(crate) shader: Shader,
    pub(crate) slot: u32,
    pub(crate) tex: u32,
    pub(crate) more: Option<u32>,
    pub(crate) mode: Mode,
    pub(crate) load: bool,
    pub(crate) vertices: u32,
    pub(crate) scissor: Option<[u32; 4]>,
}

pub(crate) struct Cached {
    key: u64,
    tex: Tex,
}

#[derive(Default)]
pub(crate) struct Scratch {
    ops: Vec<Op>,
    exts: Vec<GpuImage>,
    kept: Vec<usize>,
    outputs: Vec<Src>,
    texts: Vec<(usize, u64)>,
    marks: Vec<damage::Mark>,
    drawn: Vec<u64>,
    sets: Vec<[Src; 11]>,
    made: Vec<Src>,
    isolated: Vec<(usize, Option<(Src, item::Rect)>)>,
    chains: Vec<Option<(u64, bool)>>,
    flocks: Vec<u64>,
    sheets: Vec<(String, Src)>,
}

pub(crate) type Image = Arc<(GpuImage, [f32; 2])>;

#[derive(Debug, Clone, Default)]
pub struct SceneAssets {
    pub images: HashMap<String, Arc<Pixels>>,
    pub fonts: HashMap<String, Arc<Vec<u8>>>,
    pub luts: HashMap<String, Arc<Lut>>,
    pub sheets: HashMap<String, Vec<f32>>,
    pub scripts: Vec<(String, String)>,
    pub films: Option<Arc<dyn Films>>,
    pub room: Option<u64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SceneStats {
    pub passes: u32,
    pub draws: u32,
    pub created: u32,
    pub compiled: u32,
    pub textures: u32,
    pub reused: u32,
    pub steps: u32,
    pub particles: u32,
    pub sim_us: u32,
    pub damage: u32,
    pub in_flight: u32,
    pub gpu_us: u32,
    pub sim_gpu_us: u32,
}
