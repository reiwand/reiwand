use super::normalized;
use crate::daemon::Daemon;
use crate::error::{Result, invalid};
use reiwand_library::{Library, PlaylistSource, SourceKind};
use std::sync::Arc;

fn kind(text: &str) -> Result<SourceKind> {
    serde_json::from_value(serde_json::json!(text)).map_err(|_| {
        invalid(format!("unknown source {text:?}; the sources are provider, library, folder and hand"))
    })
}

fn at(sources: &[PlaylistSource], index: u32) -> Result<usize> {
    let index = index as usize;
    match index < sources.len() {
        true => Ok(index),
        false => Err(invalid(format!("the playlist has no source {index}; it has {}", sources.len()))),
    }
}

impl Daemon {
    fn value(self: &Arc<Self>, kind: SourceKind, value: &str) -> Result<String> {
        match kind {
            SourceKind::Library => Ok(value.to_owned()),
            SourceKind::Hand if value.is_empty() => Ok(String::new()),
            SourceKind::Hand => Err(invalid("a source chosen by hand takes no value")),
            SourceKind::Folder => Ok(self.folder_known(value)?.to_string_lossy().into_owned()),
            SourceKind::Provider if self.state().config.providers.contains_key(value) => Ok(value.to_owned()),
            SourceKind::Provider => Err(invalid(format!("no provider {value:?} is set up; add it first"))),
        }
    }

    fn change_sources(
        &self,
        key: &str,
        change: impl FnOnce(&mut Library, &mut Vec<PlaylistSource>) -> Result<()>,
    ) -> Result<()> {
        self.edit_playlist(key, |lib, info| {
            let mut sources = info.sources.clone();
            change(lib, &mut sources)?;
            lib.set_playlist_sources(&info.uid, &sources)?;
            Ok(Vec::new())
        })
    }

    pub fn add_playlist_source(
        self: &Arc<Self>,
        key: &str,
        kind_name: &str,
        value: &str,
        weight: u32,
    ) -> Result<u32> {
        let kind = kind(kind_name)?;
        let value = self.value(kind, value)?;
        let mut added = 0;
        self.change_sources(key, |lib, sources| {
            let value = match kind {
                SourceKind::Library => normalized(lib, &value)?.unwrap_or_default(),
                _ => value,
            };
            sources.push(PlaylistSource::new(kind, value, weight));
            added = sources.len() as u32 - 1;
            Ok(())
        })?;
        Ok(added)
    }

    pub fn set_playlist_source(
        self: &Arc<Self>,
        key: &str,
        index: u32,
        value: &str,
        weight: u32,
    ) -> Result<()> {
        let info = self.store.read(|lib| lib.playlist(key))?;
        let kind = info.sources[at(&info.sources, index)?].kind;
        let value = self.value(kind, value)?;
        self.change_sources(key, |lib, sources| {
            let value = match kind {
                SourceKind::Library => normalized(lib, &value)?.unwrap_or_default(),
                _ => value,
            };
            let index = at(sources, index)?;
            sources[index] = PlaylistSource::new(kind, value, weight);
            Ok(())
        })
    }

    pub fn remove_playlist_source(&self, key: &str, index: u32) -> Result<()> {
        self.change_sources(key, |_, sources| {
            let index = at(sources, index)?;
            sources.remove(index);
            Ok(())
        })
    }

    pub fn forget_playlist_source(&self, key: &str, index: u32) -> Result<Vec<String>> {
        let mut forgotten = Vec::new();
        self.change_sources(key, |lib, sources| {
            let index = at(sources, index)?;
            if sources[index].kind == SourceKind::Hand {
                forgotten = lib.clear_entries(key)?;
            }
            sources.remove(index);
            Ok(())
        })?;
        Ok(forgotten)
    }

    pub fn move_playlist_source(&self, key: &str, from: u32, to: u32) -> Result<()> {
        self.change_sources(key, |_, sources| {
            let (from, to) = (at(sources, from)?, at(sources, to)?);
            let source = sources.remove(from);
            sources.insert(to, source);
            Ok(())
        })
    }
}
