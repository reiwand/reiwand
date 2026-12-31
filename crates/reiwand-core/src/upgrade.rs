use crate::config::Config;
use crate::settings::Library;
use crate::store::{ConfigError, write_private};
use std::path::{Path, PathBuf};
use toml_edit::{DocumentMut, value};

const FROM: i64 = 1;

pub fn upgraded(old: &str) -> Option<String> {
    let mut doc = old.parse::<DocumentMut>().ok()?;
    if doc.get("format")?.as_integer()? != FROM {
        return None;
    }
    let library = doc.get_mut("library")?.as_table_like_mut()?;
    if !library.contains_key("picture_cache_mb") {
        library.insert("picture_cache_mb", value(i64::from(Library::default().picture_cache_mb)));
    }
    doc["format"] = value(i64::from(Config::FORMAT));
    Some(doc.to_string())
}

pub fn upgrade(path: &Path) -> Result<Option<PathBuf>, ConfigError> {
    let Ok(old) = std::fs::read_to_string(path) else { return Ok(None) };
    let Some(fresh) = upgraded(&old) else { return Ok(None) };
    let kept = path.with_added_extension(format!("format-{FROM}"));
    write_private(&kept, old.as_bytes())?;
    write_private(path, fresh.as_bytes())?;
    Ok(Some(kept))
}
