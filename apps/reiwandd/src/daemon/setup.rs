use crate::compositor::Settings;
use reiwand_core::{Config, Playback, Transition, dbus};
use zbus::fdo;

pub(crate) fn first_load(
    path: &std::path::Path,
    store: &crate::store::Store,
) -> anyhow::Result<Result<Config, reiwand_core::ConfigError>> {
    use anyhow::Context;
    convert_scenes(store);
    if !path.exists() {
        Config::first_start(path).context("cannot write the first configuration")?;
    }
    if let Some(kept) = reiwand_core::upgrade::upgrade(path).context("cannot convert the configuration")? {
        tracing::info!("the configuration was converted to this version; the earlier file is kept beside it");
        tracing::debug!(kept = %kept.display(), "earlier configuration");
    }
    let loaded = crate::controls::load(path, store, true);
    if let Err(e @ reiwand_core::ConfigError::Format { .. }) = &loaded {
        anyhow::bail!("{e}");
    }
    Ok(loaded)
}

fn convert_scenes(store: &crate::store::Store) {
    let sources = store.read(|library| library.sources()).unwrap_or_default();
    let own = ["packages", "files", "scenes"].map(|dir| store.data.join(dir));
    let (mut done, limits) = (Vec::new(), reiwand_format::Limits::default());
    for root in own.iter().chain(sources.iter().map(|source| &source.path)) {
        reiwand_format::upgrade::packages(root, &limits, &mut done);
    }
    let converted = done.iter().filter(|(_, result)| result.is_ok()).count();
    if converted > 0 {
        tracing::info!(
            converted,
            "the scenes of the earlier version were converted to this one; each earlier file is kept beside it"
        );
    }
    for (path, result) in &done {
        if let Err(e) = result {
            tracing::warn!(
                "a scene of the earlier version could not be converted; its file is left as it was"
            );
            tracing::debug!(path = %path.display(), "{e}");
        }
    }
}

pub(crate) fn settings(config: &Config) -> Settings {
    let playback = config.playback.sanitized();
    let transition =
        std::time::Duration::from_millis(config.transition.duration_ms.min(Transition::MAX_MS).into());
    let Playback { max_fps, volume, muted, software_parallax, allow_flashing, scene_sound, quality, .. } =
        playback;
    let duck = crate::duck::gain();
    Settings {
        transition,
        max_fps,
        volume,
        muted,
        software_parallax,
        flash_guard: !allow_flashing,
        scene_sound,
        duck,
        quality,
        less_motion: config.transition.less_motion,
    }
}

pub(crate) fn output_name(output: &str) -> fdo::Result<String> {
    let output = output.trim();
    if output.len() > 128 || output.chars().any(char::is_control) {
        return Err(fdo::Error::InvalidArgs("invalid output name".into()));
    }
    Ok(if output.is_empty() { dbus::DEFAULT_OUTPUT.to_owned() } else { output.to_owned() })
}
