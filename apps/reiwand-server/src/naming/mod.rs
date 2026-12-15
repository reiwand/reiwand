use crate::App;
use crate::lang::{Lang, current};
use reiwand_format::Limits;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

mod tables;

use tables::{FACETS, TAGS};

type Said = (String, String);
type Seen = Mutex<HashMap<(String, &'static str), Option<Said>>>;

fn seen() -> &'static Seen {
    static SEEN: OnceLock<Seen> = OnceLock::new();
    SEEN.get_or_init(Mutex::default)
}

/// Where a package file is: published in its repository, held for review, or just uploaded.
pub struct Found<'a> {
    pub sha: &'a str,
    pub repo: &'a str,
    pub id: &'a str,
    pub version: &'a str,
}

fn read(app: &App, at: &Found, lang: &str) -> Option<Said> {
    let published = crate::scope::resolve(app, at.repo)
        .ok()
        .map(|r| r.dir.join("packages").join(at.id).join(format!("{}.wpak", at.version)));
    let kept = ["held", "blobs"].map(|place| app.cfg.data.join(place).join(format!("{}.wpak", at.sha)));
    let path = published.into_iter().chain(kept).find(|p| p.is_file())?;
    let m = reiwand_format::open(&path, &Limits::default()).ok()?.manifest;
    let wanted = [lang.to_owned()];
    Some((m.title_in(&wanted), m.pick(&m.description, &wanted))).filter(|(title, _)| !title.is_empty())
}

/// The title and description of a package file in the reader's language, read once per file.
pub fn said(app: &App, at: &Found) -> Option<Said> {
    if at.sha.is_empty() {
        return None;
    }
    let lang = current().code();
    let key = (at.sha.to_owned(), lang);
    let cached = seen().lock().unwrap_or_else(PoisonError::into_inner).get(&key).cloned();
    cached.unwrap_or_else(|| {
        let found = read(app, at, lang);
        seen().lock().unwrap_or_else(PoisonError::into_inner).insert(key, found.clone());
        found
    })
}

/// Puts the title and description of the package in the reader's language when its manifest has
/// them; the stored ones stay when the file cannot be read. The item names its package `id` or
/// `package`, and carries `sha256`, `repo` and `version`.
pub fn localize(app: &App, item: &mut Value) {
    let text = |key: &str| item[key].as_str().unwrap_or_default().to_owned();
    let id = if item["id"].is_string() { text("id") } else { text("package") };
    let (sha, repo, version) = (text("sha256"), text("repo"), text("version"));
    let at = Found { sha: &sha, repo: &repo, id: &id, version: &version };
    if let Some((title, description)) = said(app, &at) {
        item["title"] = Value::String(title);
        item["description"] = Value::String(description);
    }
}

fn word_of(table: &[(&str, &str, &str)], id: &str) -> String {
    match table.iter().find(|(key, ..)| *key == id) {
        Some((_, en, es)) => (if current() == Lang::Es { es } else { en }).to_string(),
        None => id.to_owned(),
    }
}

fn listed(table: &[(&str, &str, &str)], value: &Value) -> String {
    let ids = value.as_array().into_iter().flatten().filter_map(Value::as_str);
    ids.map(|id| word_of(table, id)).collect::<Vec<_>>().join(", ")
}

pub fn tags(value: &Value) -> String {
    listed(&TAGS, value)
}

pub fn facets(value: &Value) -> String {
    listed(&FACETS, value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::within;
    use serde_json::json;

    #[test]
    fn tags_and_facets_read_as_words() {
        let (tags, facets) =
            (json!(["example", "landscape", "my-own"]), json!(["1080p", "pointer", "desktop"]));
        let es = within(Lang::Es, || (super::tags(&tags), super::facets(&facets)));
        assert_eq!(es.0, "Ejemplo, Paisaje, my-own");
        assert_eq!(es.1, "Full HD, Sigue al puntero, Funciona en el escritorio");
        let en = within(Lang::En, || super::tags(&tags));
        assert_eq!(en, "Example, Landscape, my-own");
        let keys: std::collections::HashSet<_> = TAGS.iter().map(|t| t.0).collect();
        assert_eq!(keys.len(), TAGS.len(), "a tag twice");
    }
}
