use crate::db::{ensure, row_id, rows};
use crate::items::Item;
use crate::query::compile;
use crate::{Error, Library, Result};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const MAX_SOURCES: usize = 8;
pub const MAX_WEIGHT: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceKind {
    Provider,
    Library,
    Folder,
    Hand,
}

impl SourceKind {
    fn as_str(self) -> &'static str {
        match self {
            SourceKind::Provider => "provider",
            SourceKind::Library => "library",
            SourceKind::Folder => "folder",
            SourceKind::Hand => "hand",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        [SourceKind::Provider, SourceKind::Library, SourceKind::Folder, SourceKind::Hand]
            .into_iter()
            .find(|kind| kind.as_str() == text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaylistSource {
    pub kind: SourceKind,
    pub value: String,
    pub weight: u32,
}

impl PlaylistSource {
    pub fn new(kind: SourceKind, value: impl Into<String>, weight: u32) -> Self {
        PlaylistSource { kind, value: value.into(), weight }
    }

    pub(crate) fn query(&self) -> Option<String> {
        match self.kind {
            SourceKind::Library => Some(self.value.clone()),
            SourceKind::Folder => Some(format!("folder:\"{}\" -kind:package", self.value)),
            SourceKind::Provider | SourceKind::Hand => None,
        }
    }
}

fn invalid(reason: String) -> Error {
    Error::Invalid("source", reason)
}

fn provider_id(id: &str) -> bool {
    let mut chars = id.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && id.len() <= 32
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

pub(crate) fn checked(sources: &[PlaylistSource]) -> Result<()> {
    ensure((1..=MAX_SOURCES).contains(&sources.len()), || {
        invalid(format!("a playlist has 1 to {MAX_SOURCES} sources, not {}", sources.len()))
    })?;
    let hands = sources.iter().filter(|s| s.kind == SourceKind::Hand).count();
    ensure(hands <= 1, || invalid("a playlist has at most one source chosen by hand".into()))?;
    for source in sources {
        ensure((1..=MAX_WEIGHT).contains(&source.weight), || {
            invalid(format!("a weight goes from 1 to {MAX_WEIGHT}, not {}", source.weight))
        })?;
        let value = source.value.as_str();
        match source.kind {
            SourceKind::Provider => {
                ensure(provider_id(value), || invalid(format!("{value:?} is no provider id")))?
            }
            SourceKind::Library => {
                ensure(!value.trim().is_empty(), || {
                    invalid("a source from the library needs a search".into())
                })?;
                compile(value, 0)?;
            }
            SourceKind::Folder => {
                let fine = Path::new(value).is_absolute()
                    && !value.contains('"')
                    && !value.chars().any(char::is_control);
                ensure(fine, || invalid(format!("{value:?} is no absolute folder path without quotes")))?;
            }
            SourceKind::Hand => {
                ensure(value.is_empty(), || invalid("a source chosen by hand has no value".into()))?
            }
        }
    }
    Ok(())
}

pub(crate) fn single_query(sources: &[PlaylistSource]) -> Option<String> {
    match sources {
        [one] if one.kind == SourceKind::Library => Some(one.value.clone()),
        _ => None,
    }
}

const TABLE: &str = "CREATE TABLE IF NOT EXISTS playlist_sources (
  playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE, pos INTEGER NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('provider', 'library', 'folder', 'hand')), value TEXT NOT NULL,
  weight INTEGER NOT NULL CHECK (weight BETWEEN 1 AND 10),
  PRIMARY KEY (playlist_id, pos)) WITHOUT ROWID";

fn exists(db: &Connection) -> Result<bool> {
    let sql = "SELECT count(*) > 0 FROM sqlite_master WHERE type = 'table' AND name = 'playlist_sources'";
    Ok(db.query_row(sql, [], |r| r.get(0))?)
}

pub(crate) fn derived(query: Option<&str>) -> PlaylistSource {
    match query {
        Some(query) => PlaylistSource::new(SourceKind::Library, query, 1),
        None => PlaylistSource::new(SourceKind::Hand, "", 1),
    }
}

pub(crate) fn load(db: &Connection, playlist: i64, query: Option<&str>) -> Result<Vec<PlaylistSource>> {
    if !exists(db)? {
        return Ok(vec![derived(query)]);
    }
    let sql = "SELECT kind, value, weight FROM playlist_sources WHERE playlist_id = ?1 ORDER BY pos";
    let stored = rows(db, sql, [playlist], |r| {
        let kind: String = r.get(0)?;
        let found = SourceKind::parse(&kind);
        let kind = found.ok_or(rusqlite::Error::InvalidColumnType(0, kind, rusqlite::types::Type::Text))?;
        Ok(PlaylistSource { kind, value: r.get(1)?, weight: r.get(2)? })
    })?;
    match stored.is_empty() || single_query(&stored).as_deref() != query {
        true => Ok(vec![derived(query)]),
        false => Ok(stored),
    }
}

pub(crate) fn forget(db: &Connection, playlist: i64) -> Result<()> {
    if exists(db)? {
        db.execute("DELETE FROM playlist_sources WHERE playlist_id = ?1", [playlist])?;
    }
    Ok(())
}

fn store(db: &Connection, playlist: i64, sources: &[PlaylistSource]) -> Result<()> {
    db.execute_batch(TABLE)?;
    db.execute("DELETE FROM playlist_sources WHERE playlist_id = ?1", [playlist])?;
    let sql =
        "INSERT INTO playlist_sources(playlist_id, pos, kind, value, weight) VALUES (?1, ?2, ?3, ?4, ?5)";
    for (pos, s) in sources.iter().enumerate() {
        db.execute(sql, params![playlist, pos as i64, s.kind.as_str(), s.value, s.weight])?;
    }
    Ok(())
}

impl Library {
    pub fn set_playlist_sources(&mut self, key: &str, sources: &[PlaylistSource]) -> Result<()> {
        checked(sources)?;
        let tx = self.db.transaction()?;
        let id = row_id(&tx, "playlist", key)?;
        store(&tx, id, sources)?;
        tx.execute("UPDATE playlists SET query = ?2 WHERE id = ?1", params![id, single_query(sources)])?;
        Ok(tx.commit()?)
    }

    pub fn playlist_sources(&self, key: &str) -> Result<Vec<PlaylistSource>> {
        Ok(self.playlist(key)?.sources)
    }

    pub(crate) fn source_items(
        &self,
        playlist: &str,
        source: &PlaylistSource,
        now: i64,
    ) -> Result<Vec<Item>> {
        if let Some(query) = source.query() {
            return self.search(&query, now, 0, u32::MAX);
        }
        if source.kind == SourceKind::Hand {
            return self.hand_items(playlist);
        }
        let ending = format!("/{}", source.value);
        let sql = "SELECT uid FROM sources WHERE kind = 'provider' AND substr(uri, -length(?1)) = ?1 LIMIT 1";
        match rows(&self.db, sql, [&ending], |r| r.get::<_, String>(0))?.first() {
            Some(uid) => self.search(&format!("source:{uid}"), now, 0, u32::MAX),
            None => Ok(Vec::new()),
        }
    }
}
