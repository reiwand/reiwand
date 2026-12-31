pub mod battery;
pub mod blank;
pub mod config;
pub mod damage;
pub mod dbus;
pub mod edit;
pub mod explicit;
pub mod filter;
pub mod fit;
pub mod gpu;
pub mod hdr;
mod keep;
pub mod layer;
pub mod layout;
pub mod loader;
pub mod locale;
pub mod lock;
pub mod markup;
pub mod message;
pub mod model;
pub mod motion;
pub mod net;
mod options;
mod outputs;
pub mod parallax;
pub mod quality;
pub mod rgb;
pub mod roots;
pub mod scratch;
pub mod services;
pub mod settings;
pub mod shortcuts;
pub mod spread;
mod stamp;
pub mod stash;
mod store;
pub mod stored;
mod template;
mod transition;
pub mod upgrade;
pub use edit::travel;

pub use battery::BatteryPause;
pub use config::{Config, ConfigError, OutputConfig, Resolved};
pub use damage::{Ages, Region};
pub use edit::Edit;
pub use filter::{Filter, Grade, Look};
pub use fit::{Fit, UvRect};
pub use gpu::{GpuChoice, Render};
pub use hdr::HdrChoice;
pub use layer::{LayerNamespace, Surfaces};
pub use layout::{Layout, Place, Screen};
pub use lock::{Lock, LockShow};
pub use parallax::{Fill, LAYERS, STANDARD_LAYERS};
pub use quality::QualityChoice;
pub use settings::{Library, Models, Pause, Playback, Repos, Transition, TransitionKind};
pub use stamp::stamped;
pub use store::{gpu_tier, quality_levels, stopped_effects};
pub use transition::LessMotion;

static VERSION: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();

#[macro_export]
macro_rules! built_version {
    () => {
        $crate::stamped().unwrap_or(match option_env!("REIWAND_VERSION") {
            Some(v) if !v.is_empty() => v,
            _ => concat!(env!("CARGO_PKG_VERSION"), "-local"),
        })
    };
}

pub fn version() -> &'static str {
    VERSION.get().copied().unwrap_or(concat!(env!("CARGO_PKG_VERSION"), "-local"))
}

pub fn set_version(version: &'static str) {
    VERSION.get_or_init(|| version);
}
