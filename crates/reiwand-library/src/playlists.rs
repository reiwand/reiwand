use crate::db::{ensure, json, label, remove, row_id, rows, uid, unique};
use crate::items::{SELECT_ITEMS, item_row};
use crate::query::compile;
use crate::sources::{self, PlaylistSource};
use crate::{Error, Item, Library, Result, Rules};
use rusqlite::{Row, params};
use serde::{Deserialize, Serialize};

const SELECT_PLAYLISTS: &str = "SELECT uid, name, query, rules, id FROM playlists";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistInfo {
    pub uid: String,
    pub name: String,
    pub query: Option<String>,
    pub rules: Rules,
    #[serde(default)]
    pub sources: Vec<PlaylistSource>,
}

fn playlist_row(row: &Row<'_>) -> rusqlite::Result<(i64, PlaylistInfo)> {
    let (uid, name, query, rules) = (row.get(0)?, row.get(1)?, row.get(2)?, json(row, 3)?);
    Ok((row.get(4)?, PlaylistInfo { uid, name, query, rules, sources: Vec::new() }))
}

fn checked<'a>(name: &'a str, query: Option<&str>) -> Result<&'a str> {
    query.map(|query| compile(query, 0)).transpose()?;
    label("name", name, 128)
}

impl Library {
    pub fn create_playlist(&mut self, name: &str, query: Option<&str>, rules: &Rules) -> Result<String> {
        let (uid, name, rules) = (uid(), checked(name, query)?, serde_json::to_string(rules)?);
        let sql = "INSERT INTO playlists(uid, name, query, rules) VALUES (?1, ?2, ?3, ?4)";
        unique(self.db.execute(sql, params![uid, name, query, rules]), "playlist", name)?;
        Ok(uid)
    }

    pub fn update_playlist(&mut self, playlist: &PlaylistInfo) -> Result<()> {
        let PlaylistInfo { uid, name, query, rules, .. } = playlist;
        let (name, rules) = (checked(name, query.as_deref())?, serde_json::to_string(rules)?);
        let tx = self.db.transaction()?;
        let id = row_id(&tx, "playlist", uid)?;
        let was: Option<String> =
            tx.query_row("SELECT query FROM playlists WHERE id = ?1", [id], |r| r.get(0))?;
        let sql = "UPDATE playlists SET name = ?2, query = ?3, rules = ?4 WHERE id = ?1";
        let changed = unique(tx.execute(sql, params![id, name, query, rules]), "playlist", name)?;
        ensure(changed == 1, || Error::NotFound("playlist", uid.clone()))?;
        if was != *query {
            sources::forget(&tx, id)?;
        }
        Ok(tx.commit()?)
    }

    fn filled(&self, found: Vec<(i64, PlaylistInfo)>) -> Result<Vec<PlaylistInfo>> {
        found
            .into_iter()
            .map(|(id, info)| {
                let sources = sources::load(&self.db, id, info.query.as_deref())?;
                Ok(PlaylistInfo { sources, ..info })
            })
            .collect()
    }

    pub fn playlists(&self) -> Result<Vec<PlaylistInfo>> {
        self.filled(rows(&self.db, &format!("{SELECT_PLAYLISTS} ORDER BY name"), [], playlist_row)?)
    }

    pub fn playlist(&self, key: &str) -> Result<PlaylistInfo> {
        let id = row_id(&self.db, "playlist", key)?;
        let found = self.db.query_row(&format!("{SELECT_PLAYLISTS} WHERE id = ?1"), [id], playlist_row)?;
        Ok(self.filled(vec![found])?.remove(0))
    }

    pub fn remove_playlist(&mut self, key: &str) -> Result<()> {
        remove(&self.db, "playlist", key)
    }

    pub fn playlist_items(&self, key: &str, now: i64) -> Result<Vec<Item>> {
        Ok(self.playlist_parts(key, now)?.into_iter().flat_map(|(_, items)| items).collect())
    }

    pub fn playlist_parts(&self, key: &str, now: i64) -> Result<Vec<(PlaylistSource, Vec<Item>)>> {
        let playlist = self.playlist(key)?;
        let parts = playlist.sources.into_iter().map(|source| {
            let items = self.source_items(&playlist.uid, &source, now)?;
            Ok((source, items))
        });
        parts.collect()
    }

    pub(crate) fn hand_items(&self, uid: &str) -> Result<Vec<Item>> {
        let sql = format!(
            "{SELECT_ITEMS} JOIN playlist_items p ON p.item_id = i.id JOIN playlists l ON l.id = p.playlist_id \
            WHERE l.uid = ?1 ORDER BY p.pos"
        );
        rows(&self.db, &sql, [uid], item_row)
    }

    pub fn item_playlists(&self, uid: &str) -> Result<Vec<PlaylistInfo>> {
        let id = row_id(&self.db, "item", uid)?;
        let sql = format!(
            "{SELECT_PLAYLISTS} WHERE query IS NULL \
            AND id IN (SELECT playlist_id FROM playlist_items WHERE item_id = ?1) ORDER BY name"
        );
        self.filled(rows(&self.db, &sql, [id], playlist_row)?)
    }
}
