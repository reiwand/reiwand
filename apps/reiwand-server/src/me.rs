use crate::account::profile;
use crate::auth::{Auth, Role, SCOPES};
use crate::creds::{self, digest};
use crate::db::{DAY, changed, now, rows};
use crate::error::{Input, Problem, Res, require};
use crate::{Reply, Router, St};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use rusqlite::{Connection, params};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router {
    Router::new()
        .route("/api/v1/me/export", get(export))
        .route("/api/v1/me/packages", get(packages))
        .route("/api/v1/me/tokens", get(|s: St, a: Auth| mine(s, a, "tokens")).post(new_token))
        .route("/api/v1/me/devices", get(|s: St, a: Auth| mine(s, a, "devices")))
        .route("/api/v1/me/author-keys", get(|s: St, a: Auth| mine(s, a, "keys")).post(new_key))
        .route("/api/v1/me/author-keys/rotate", post(crate::authors::rotate))
        .route("/api/v1/me/{what}/{id}", delete(remove))
}

const TOKENS: &str = "SELECT id, name, scopes, device_id, created_at, used_at, expires_at FROM tokens \
                      WHERE user_id = ?1";
const DEVICES: &str = "SELECT id, 'Device ' || number AS name, platform, created_at, \
                       seen_at FROM devices WHERE user_id = ?1 ORDER BY number";
pub const DEVICE_ROW: &str = "DELETE FROM devices WHERE id = ?1 AND user_id = ?2";
const KEYS: &str = "SELECT fingerprint, public_key, created_at FROM author_keys WHERE user_id = ?1";
const UPLOADS: &str = "SELECT id, state, errors, created_at FROM uploads WHERE user_id = ?1 \
                       AND state != 'done' ORDER BY created_at DESC LIMIT 50";
const VERSIONS: &str = "SELECT v.repo, v.package_id AS package, v.version, v.title, v.sha256, v.state, v.created_at, \
                        v.published_at, CASE v.listed WHEN 0 THEN 'unlisted' ELSE 'public' END AS visibility, \
                        c.decision, c.statement FROM versions v \
                        LEFT JOIN cases c ON c.id = (SELECT id FROM cases WHERE version_id = v.id \
                        AND decided_at IS NOT NULL ORDER BY decided_at DESC LIMIT 1) \
                        WHERE v.uploaded_by = ?1 ORDER BY v.created_at DESC";

pub fn listing(c: &Connection, user: i64, what: &str) -> Res<Vec<Value>> {
    let sql = match what {
        "tokens" => TOKENS,
        "devices" => DEVICES,
        "keys" => KEYS,
        "uploads" => UPLOADS,
        _ => VERSIONS,
    };
    rows(c, sql, [user])
}

async fn mine(State(app): St, auth: Auth, what: &'static str) -> Reply {
    Ok(Json(json!({"items": app.db.run(move |c| listing(c, auth.user, what)).await?})))
}

async fn packages(State(app): St, auth: Auth) -> Reply {
    auth.scope("upload")?;
    let lists =
        app.db.run(move |c| Ok((listing(c, auth.user, "versions")?, listing(c, auth.user, "uploads")?)));
    let (versions, uploads) = lists.await?;
    Ok(Json(json!({"items": versions, "uploads": uploads})))
}

async fn export(State(app): St, auth: Auth) -> Reply {
    auth.browser()?;
    let user = auth.user;
    let out = app.db.run(move |c| {
        let mut out = json!({"profile": profile(c, user)?});
        for what in ["tokens", "devices", "keys", "versions", "uploads"] {
            out[what] = listing(c, user, what)?.into();
        }
        Ok(out)
    });
    Ok(Json(out.await?))
}

#[derive(Deserialize)]
struct NewToken {
    name: String,
    #[serde(default)]
    scopes: String,
    #[serde(default)]
    days: Option<i64>,
    #[serde(default, rename = "scope:catalog:read")]
    read: Option<String>,
    #[serde(default, rename = "scope:upload")]
    upload: Option<String>,
    #[serde(default, rename = "scope:account")]
    account: Option<String>,
    #[serde(default, rename = "scope:mod")]
    moderate: Option<String>,
    #[serde(default, rename = "scope:admin")]
    admin: Option<String>,
}

async fn new_token(State(app): St, auth: Auth, Input(t): Input<NewToken>) -> Res<impl IntoResponse> {
    auth.browser()?;
    let boxes = [(&t.read, "catalog:read"), (&t.upload, "upload"), (&t.account, "account")];
    let boxes = boxes.into_iter().chain([(&t.moderate, "mod"), (&t.admin, "admin")]);
    let ticked = boxes.filter(|(on, _)| on.is_some()).map(|(_, scope)| scope);
    let mut scopes: Vec<&str> = t.scopes.split([' ', ',']).filter(|s| !s.is_empty()).chain(ticked).collect();
    scopes.sort_by_key(|s| SCOPES.iter().position(|k| k == s));
    scopes.dedup();
    let known = !scopes.is_empty() && scopes.iter().all(|s| SCOPES.contains(s));
    require(known, format!("scopes: some of {}", SCOPES.join(" ")))?;
    require(!t.name.trim().is_empty() && t.name.chars().count() <= 64, "name: 1 to 64 characters")?;
    let (moderate, administer) = (scopes.contains(&"mod"), scopes.contains(&"admin"));
    require(!moderate || auth.role >= Role::Moderator, "scopes: mod needs the moderator role")?;
    require(!administer || auth.role >= Role::Admin, "scopes: admin needs the admin role")?;
    let (days, most) =
        if moderate || administer { (t.days.unwrap_or(30), 90) } else { (t.days.unwrap_or(365), 365) };
    require((1..=most).contains(&days), "days: 1 to 365, at most 90 for mod and admin scopes")?;
    let (token, scopes, expires) = (creds::token('p'), scopes.join(" "), now() + days * DAY);
    let (hash, shown, name) = (digest(&token), scopes.clone(), t.name.trim().to_string());
    let called = name.clone();
    let sql = "INSERT INTO tokens (user_id, name, hash, scopes, created_at, expires_at) \
               VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
    let id = app.db.run(move |c| {
        c.execute(sql, params![auth.user, name, hash, scopes, now(), expires])?;
        Ok(c.last_insert_rowid())
    });
    let id = id.await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({"id": id, "name": called, "token": token, "scopes": shown, "expires_at": expires})),
    ))
}

#[derive(Deserialize)]
struct NewKey {
    public_key: String,
}

async fn new_key(State(app): St, auth: Auth, Input(k): Input<NewKey>) -> Res<impl IntoResponse> {
    auth.scope("upload")?;
    let key = reiwand_format::public_key(&k.public_key).map_err(|e| Problem::bad(e.to_string()))?;
    let fingerprint = reiwand_format::fingerprint(&key).map_err(|e| Problem::bad(e.to_string()))?;
    let fp = fingerprint.clone();
    let sql = "INSERT INTO author_keys (fingerprint, user_id, public_key, created_at) \
               VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO NOTHING";
    let (user, public) = (auth.user, key.clone());
    let added = app.db.run(move |c| Ok(c.execute(sql, params![fp, user, public, now()])?)).await?;
    require(added > 0, "this key is already registered")?;
    if let Err(e) = crate::authors::publish(&app, user, Some(key), None).await {
        let (sql, fp) = ("DELETE FROM author_keys WHERE fingerprint = ?1", fingerprint.clone());
        app.db.run(move |c| Ok(c.execute(sql, [fp])?)).await?;
        return Err(e);
    }
    Ok((StatusCode::CREATED, Json(json!({"fingerprint": fingerprint}))))
}

async fn remove(State(app): St, auth: Auth, Path((what, id)): Path<(String, String)>) -> Res<StatusCode> {
    let sql = match what.as_str() {
        "tokens" => auth
            .browser()
            .map(|()| "DELETE FROM tokens WHERE id = ?1 AND user_id = ?2 AND device_id IS NULL")?,
        "devices" if auth.device.as_deref() == Some(id.as_str()) => DEVICE_ROW,
        "devices" => auth.browser().map(|()| DEVICE_ROW)?,
        "author-keys" => auth
            .scope("upload")
            .map(|()| "DELETE FROM author_keys WHERE fingerprint = ?1 AND user_id = ?2")?,
        _ => return Err(Problem::missing("collection")),
    };
    erase(&app, auth.user, what, id, sql).await
}

pub async fn erase(
    app: &std::sync::Arc<crate::App>,
    user: i64,
    what: String,
    id: String,
    sql: &'static str,
) -> Res<StatusCode> {
    let key = (what == "author-keys").then(|| id.clone());
    app.db.run(move |c| changed(c.execute(sql, params![id, user])?, "item")).await?;
    crate::authors::publish(app, user, None, key).await?;
    Ok(StatusCode::NO_CONTENT)
}
