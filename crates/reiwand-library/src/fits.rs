use crate::db::{ensure, item_ids};
use crate::{Error, Library, Result};
use rusqlite::{OptionalExtension, params};

pub(crate) const TABLE: &str = "CREATE TABLE IF NOT EXISTS item_fits (
  item_id INTEGER PRIMARY KEY REFERENCES items(id) ON DELETE CASCADE,
  fit TEXT NOT NULL) WITHOUT ROWID;";

pub(crate) fn present(db: &rusqlite::Connection) -> Result<bool> {
    let sql = "SELECT count(*) > 0 FROM sqlite_master WHERE type = 'table' AND name = 'item_fits'";
    Ok(db.query_row(sql, [], |row| row.get(0))?)
}

impl Library {
    pub fn fit(&self, uid: &str) -> Result<Option<String>> {
        let sql = "SELECT f.fit FROM item_fits f JOIN items i ON i.id = f.item_id WHERE i.uid = ?1";
        match self.db.query_row(sql, [uid], |row| row.get(0)).optional() {
            Err(rusqlite::Error::SqliteFailure(_, Some(text))) if text.starts_with("no such table") => {
                Ok(None)
            }
            other => Ok(other?),
        }
    }

    pub fn set_fit_many(&mut self, uids: &[&str], fit: Option<&str>) -> Result<()> {
        let bad = fit.is_some_and(|f| f.is_empty() || f.len() > 16);
        ensure(!bad, || Error::Invalid("fit", "a fit is one word".into()))?;
        let tx = self.db.transaction()?;
        for id in item_ids(&tx, uids)? {
            match fit {
                Some(fit) => tx.execute(
                    "INSERT INTO item_fits (item_id, fit) VALUES (?1, ?2)
                     ON CONFLICT(item_id) DO UPDATE SET fit = excluded.fit",
                    params![id, fit],
                )?,
                None => tx.execute("DELETE FROM item_fits WHERE item_id = ?1", [id])?,
            };
        }
        Ok(tx.commit()?)
    }
}

#[cfg(test)]
mod tests {
    use crate::Library;

    #[test]
    fn a_fit_belongs_to_its_item() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.png");
        std::fs::write(&file, "a").unwrap();
        let mut lib = Library::open(dir.path().join("library.db")).unwrap();
        let uid = lib.import_file(&file, 1).unwrap();
        assert_eq!(lib.fit(&uid).unwrap(), None);
        lib.set_fit_many(&[&uid], Some("fit")).unwrap();
        assert_eq!(lib.fit(&uid).unwrap().as_deref(), Some("fit"));
        lib.set_fit_many(&[&uid], None).unwrap();
        assert_eq!(lib.fit(&uid).unwrap(), None);
        assert!(lib.set_fit_many(&[&uid], Some("")).is_err());
    }

    #[test]
    fn a_library_without_the_table_gains_it_and_keeps_its_version() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.db");
        let file = dir.path().join("a.png");
        std::fs::write(&file, "a").unwrap();
        let uid = Library::open(&path).unwrap().import_file(&file, 1).unwrap();
        let db = rusqlite::Connection::open(&path).unwrap();
        db.execute_batch("DROP TABLE item_fits").unwrap();
        drop(db);
        assert_eq!(Library::open_read_only(&path).unwrap().fit(&uid).unwrap(), None);
        let mut lib = Library::open(&path).unwrap();
        lib.set_fit_many(&[&uid], Some("tile")).unwrap();
        let version: u32 = lib.db.pragma_query_value(None, "user_version", |row| row.get(0)).unwrap();
        assert_eq!((lib.fit(&uid).unwrap().as_deref(), version), (Some("tile"), crate::db::SCHEMA_VERSION));
    }
}
