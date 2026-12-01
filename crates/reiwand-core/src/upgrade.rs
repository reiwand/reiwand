use crate::config::Config;
use crate::store::{ConfigError, write_private};
use std::path::{Path, PathBuf};
use toml_edit::{DocumentMut, Item, TableLike, value};

pub const FROM: i64 = 3;
const DROPPED: &[&str] = &["min-q1", "min-q2"];

#[derive(Debug, PartialEq, Eq)]
pub enum Upgraded {
    Nothing,
    Done { backup: PathBuf },
}

pub fn backup_of(path: &Path) -> PathBuf {
    path.with_added_extension(format!("format-{FROM}"))
}

pub fn config(path: &Path) -> Result<Upgraded, ConfigError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Upgraded::Nothing),
        Err(source) => return Err(ConfigError::Read { path: path.into(), source }),
    };
    let failed = |why: String| ConfigError::Upgrade { path: path.display().to_string(), why };
    let Some(upgraded) = convert(&text).map_err(failed)? else { return Ok(Upgraded::Nothing) };
    Config::parse(&upgraded).map_err(|e| failed(e.to_string()))?;
    let backup = backup_of(path);
    if !backup.exists() {
        write_private(&backup, text.as_bytes())?;
    }
    write_private(path, upgraded.as_bytes())?;
    Ok(Upgraded::Done { backup })
}

pub fn convert(text: &str) -> Result<Option<String>, String> {
    let mut doc = text.parse::<DocumentMut>().map_err(|e| e.message().trim().replace('\n', "; "))?;
    if doc.get("format").and_then(Item::as_integer) != Some(FROM) {
        return Ok(None);
    }
    doc["format"] = value(i64::from(Config::FORMAT));
    if let Some(playback) = doc.get_mut("playback").and_then(Item::as_table_like_mut) {
        playback.remove("auto_pace");
    }
    automatic(doc.as_table_mut());
    Ok(Some(doc.to_string()))
}

fn automatic(table: &mut dyn TableLike) {
    for (key, item) in table.iter_mut() {
        if key == "quality" && item.as_str().is_some_and(|word| DROPPED.contains(&word)) {
            let decor = item.as_value().map(|v| v.decor().clone());
            *item = value("auto");
            if let (Some(decor), Some(v)) = (decor, item.as_value_mut()) {
                *v.decor_mut() = decor;
            }
        } else if let Some(inner) = item.as_table_like_mut() {
            automatic(inner);
        }
    }
}
