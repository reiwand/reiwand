use crate::db::{now, one, rows};
use crate::error::Res;
use rusqlite::Connection;
use serde_json::{Value, json};

macro_rules! after {
    () => {
        "CASE WHEN v.state = 'pending' THEN (SELECT v2.version FROM versions v2 \
        WHERE v2.repo = v.repo AND v2.package_id = v.package_id AND v2.id > v.id ORDER BY v2.id DESC LIMIT 1) END AS newer, \
        CASE WHEN v.state = 'pending' THEN (SELECT c2.id FROM cases c2 JOIN versions v2 ON v2.id = c2.version_id \
        WHERE v2.repo = v.repo AND v2.package_id = v.package_id AND v2.id > v.id AND c2.state = 'open' \
        ORDER BY v2.id DESC LIMIT 1) END AS newer_case, \
        NOT EXISTS (SELECT 1 FROM versions v3 WHERE v3.repo = v.repo AND v3.package_id = v.package_id AND v3.id < v.id) AS first_upload"
    };
}
pub(crate) use after;

const CASE: &str = concat!(
    "SELECT c.id, c.reason, c.detail, c.priority, c.created_at, c.state, c.decision, c.statement, \
    v.repo, v.package_id AS package, v.version, v.title, v.kind, v.state AS version_state, v.sha256, v.license, \
    v.signer, v.asks, v.photosensitive, v.content, v.created_at AS uploaded_at, v.uploaded_by AS uploader_id, \
    u.handle AS uploader, ",
    after!(),
    " FROM cases c JOIN versions v ON v.id = c.version_id \
    LEFT JOIN users u ON u.id = v.uploaded_by WHERE c.id = ?1"
);

const HIDDEN: &str = "SELECT p.repo, p.id, p.hidden AS reason, p.hidden_at, u.handle AS owner, \
    (SELECT v.title FROM versions v WHERE v.repo = p.repo AND v.package_id = p.id ORDER BY v.created_at DESC LIMIT 1) AS title, \
    (SELECT v.sha256 FROM versions v WHERE v.repo = p.repo AND v.package_id = p.id AND v.state = 'published' \
     ORDER BY v.created_at DESC LIMIT 1) AS sha256, \
    (SELECT v.version FROM versions v WHERE v.repo = p.repo AND v.package_id = p.id AND v.state = 'published' \
     ORDER BY v.created_at DESC LIMIT 1) AS version \
    FROM packages p LEFT JOIN users u ON u.id = p.owner_id WHERE p.hidden IS NOT NULL ORDER BY p.hidden_at DESC";

pub fn case(c: &Connection, id: i64) -> Res<Option<Value>> {
    Ok(rows(c, CASE, [id])?.into_iter().next())
}

const REMOVED: &str = "SELECT v.repo, v.package_id AS id, c.statement AS reason, c.decided_at AS hidden_at, \
    u.handle AS owner, v.title, v.version, v.sha256, c.id AS \"case\" FROM versions v \
    JOIN cases c ON c.id = (SELECT MAX(c2.id) FROM cases c2 WHERE c2.version_id = v.id) \
    LEFT JOIN users u ON u.id = v.uploaded_by WHERE v.state = 'removed' AND c.decision = 'remove'";

pub fn hidden(c: &Connection) -> Res<Vec<Value>> {
    let mut items = rows(c, HIDDEN, [])?;
    items.extend(rows(c, REMOVED, [])?);
    items.sort_by_key(|h| std::cmp::Reverse(h["hidden_at"].as_i64().unwrap_or(0)));
    Ok(items)
}

pub fn history(c: &Connection, case: &Value) -> Res<Value> {
    let (user, current) = (case["uploader_id"].as_i64(), case["package"].as_str().unwrap_or_default());
    let Some(user) = user else { return Ok(json!({"known": false})) };
    let (repo, version) =
        (case["repo"].as_str().unwrap_or_default(), case["version"].as_str().unwrap_or_default());
    let same = "NOT (repo = ?3 AND package_id = ?4 AND version = ?5)";
    let tally = |state: &str| {
        let sql = format!("SELECT COUNT(*) FROM versions WHERE uploaded_by = ?1 AND state = ?2 AND {same}");
        one::<i64>(c, &sql, rusqlite::params![user, state, repo, current, version])
            .map(Option::unwrap_or_default)
    };
    let total = format!("SELECT COUNT(*) FROM versions WHERE uploaded_by = ?1 AND ?2 = ?2 AND {same}");
    let earlier =
        one::<i64>(c, &total, rusqlite::params![user, 1, repo, current, version])?.unwrap_or_default();
    let strikes = "SELECT COUNT(*) FROM strikes WHERE user_id = ?1 AND expires_at > ?2";
    let strikes = one::<i64>(c, strikes, rusqlite::params![user, now()])?.unwrap_or_default();
    let since = one::<i64>(c, "SELECT created_at FROM users WHERE id = ?1", [user])?.unwrap_or_default();
    Ok(json!({
        "known": true, "earlier": earlier, "published": tally("published")?, "rejected": tally("rejected")?,
        "strikes": strikes, "since": since,
    }))
}

pub fn newer(c: &Connection, version_id: i64) -> Res<Option<String>> {
    let sql = "SELECT v2.version FROM versions v2 JOIN versions v ON v.id = ?1 \
               WHERE v2.repo = v.repo AND v2.package_id = v.package_id AND v2.id > v.id ORDER BY v2.id DESC LIMIT 1";
    one::<String>(c, sql, [version_id])
}

#[cfg(test)]
mod tests {
    use super::history;
    use serde_json::json;

    #[test]
    fn the_history_keeps_the_same_id_in_two_repositories_apart() {
        let mut c = rusqlite::Connection::open_in_memory().unwrap();
        crate::db::create(&mut c).unwrap();
        c.pragma_update(None, "foreign_keys", "OFF").unwrap();
        c.execute(
            "INSERT INTO users (id, handle, role, status, quota_bytes, created_at) VALUES (1, 'ana', 'user', 'active', 1, 0)",
            [],
        )
        .unwrap();
        let sql = "INSERT INTO versions (repo, package_id, version, sha256, size, kind, title, description, license, \
                   tags, authors, state, uploaded_by, created_at, facets, listed, asks) VALUES (?1, 'org.example.a', ?2, 'x', 1, \
                   'image', 't', 'd', 'CC0-1.0', '[]', '[]', ?3, 1, 1, '[]', 1, '[]')";
        for (repo, version, state) in [("main", "1.0.0", "published"), ("other", "1.0.0", "rejected")] {
            c.execute(sql, rusqlite::params![repo, version, state]).unwrap();
        }
        let case = |repo: &str| json!({"uploader_id": 1, "package": "org.example.a", "version": "1.0.0", "repo": repo});
        for repo in ["main", "other"] {
            let found = history(&c, &case(repo)).unwrap();
            assert_eq!(found["earlier"], 1, "{repo}: {found}");
        }
        let found = history(&c, &case("main")).unwrap();
        assert_eq!((found["published"].as_i64(), found["rejected"].as_i64()), (Some(0), Some(1)));
    }
}
