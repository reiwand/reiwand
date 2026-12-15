use crate::auth::{Auth, Role};
use crate::db::{audit, now, one, rows};
use crate::error::{Input, Problem, Res};
use crate::lang::{t, tf};
use crate::mod_page::{Lead, Seen, ago, screen};
use crate::moderation::open_cases;
use crate::review::{Decision, decide};
use crate::said::Said;
use crate::ui::{Row, rows as list_rows, subheading};
use crate::web::text;
use crate::{App, St};
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::post;
use maud::{Markup, html};
use rusqlite::{Connection, params};
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;

pub fn routes() -> crate::Router {
    crate::Router::new()
        .route("/mod/withdrawn", post(back))
        .route("/mod/blocked", post(block))
        .route("/mod/hide", post(hide))
}

#[derive(Default)]
pub struct Hiding {
    pub repo: String,
    pub id: String,
    pub reason: String,
    pub wrong_id: Option<String>,
    pub wrong_reason: Option<&'static str>,
}

fn told(to: &str, text: &str) -> Response {
    let said = Said { good: true, field: String::new(), text: text.to_string() };
    ([(header::SET_COOKIE, said.cookie())], Redirect::to(to)).into_response()
}

#[derive(Default)]
pub struct Blocking {
    pub sha256: String,
    pub reason: String,
    pub error: Option<&'static str>,
}

pub fn blocked(c: &Connection) -> Res<Vec<Value>> {
    rows(c, "SELECT sha256, reason, created_at FROM blocklist ORDER BY created_at DESC", [])
}

pub fn list(items: &[Value], new: Option<&str>) -> Markup {
    let row = |b: &Value| {
        let line = tf("blocked {}", &[&ago(b["created_at"].as_i64().unwrap_or(0))]);
        let row = Row::new(html! { (text(b, "reason")) })
            .value(html! { span { (line) } code.fact { (text(b, "sha256")) } });
        if new == b["sha256"].as_str() { row.lit() } else { row }
    };
    html! {
        div #blocked {
            (subheading(t("Blocked files")))
            @if items.is_empty() { p.text { (t("None.")) } } @else { (list_rows(items.iter().map(row).collect(), false)) }
        }
    }
}

fn moderator(auth: Option<Auth>) -> Option<Auth> {
    auth.filter(|a| a.role >= Role::Moderator)
}

#[derive(Deserialize)]
struct Back {
    key: String,
}

async fn back(State(app): St, auth: Option<Auth>, Input(b): Input<Back>) -> Res<Response> {
    let Some(auth) = moderator(auth) else { return Ok(Redirect::to("/login?next=/mod").into_response()) };
    if let Some(case) = b.key.strip_prefix("case-").and_then(|n| n.parse::<i64>().ok()) {
        let d =
            Decision { decision: "restore".into(), statement: String::new(), reason: None, strike: false };
        decide(&app, Some(auth.user), case, d).await?;
        return Ok(Redirect::to(&format!("/mod?decided={case}")).into_response());
    }
    let (repo, id) = b.key.split_once('/').ok_or_else(|| Problem::bad("key: repository/identifier"))?;
    crate::hiding::mark(&app, &auth, repo, id, "", false).await?;
    Ok(told("/mod#withdrawn", t("The wallpaper is back in the catalog.")))
}

#[derive(Deserialize)]
struct Block {
    #[serde(default)]
    sha256: String,
    #[serde(default)]
    reason: String,
}

async fn block(State(app): St, auth: Option<Auth>, Input(b): Input<Block>) -> Res<Response> {
    let Some(auth) = moderator(auth) else { return Ok(Redirect::to("/login?next=/mod").into_response()) };
    let sha = b.sha256.trim().to_ascii_lowercase();
    let reason = b.reason.trim().to_string();
    let hex = sha.len() == 64 && sha.bytes().all(|x| x.is_ascii_hexdigit());
    let error = match (hex, reason.is_empty()) {
        (false, _) => Some(t("Paste the 64 letters and digits of the file’s SHA-256.")),
        (true, true) => Some(t("Write why the file is blocked.")),
        _ => None,
    };
    if error.is_some() {
        return refuse(&app, &auth, Blocking { sha256: b.sha256, reason, error }).await;
    }
    let (key, user) = (sha.clone(), auth.user);
    app.db
        .run(move |c| {
            let sql = "INSERT OR REPLACE INTO blocklist (sha256, reason, created_at) VALUES (?1, ?2, ?3)";
            c.execute(sql, params![key, reason, now()])?;
            audit(c, Some(user), "block", &key, &reason)
        })
        .await?;
    Ok(told(&format!("/mod?blocked={sha}#blocked"), t("The file is blocked: it cannot be uploaded again.")))
}

#[derive(Deserialize)]
struct Hide {
    #[serde(default)]
    repo: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    reason: String,
}

async fn hide(State(app): St, auth: Option<Auth>, Input(h): Input<Hide>) -> Res<Response> {
    let Some(auth) = moderator(auth) else { return Ok(Redirect::to("/login?next=/mod").into_response()) };
    let repo = if h.repo.is_empty() { crate::scope::first(&app) } else { h.repo };
    let repo = crate::scope::resolve(&app, &repo)?.name.clone();
    let (id, reason) = (h.id.trim().to_string(), h.reason.trim().to_string());
    let sql = "SELECT hidden IS NOT NULL FROM packages WHERE repo = ?1 AND id = ?2";
    let (named, key) = (repo.clone(), id.clone());
    let hidden = app.db.run(move |c| one::<bool>(c, sql, params![named, key])).await?;
    let wrong_id = match hidden {
        _ if id.is_empty() => Some(t("Write the identifier of the wallpaper.").to_string()),
        None => Some(tf(
            "No wallpaper has the identifier “{}” in {}. Copy it from the page of the wallpaper, under Details, and try again.",
            &[&id, &repo],
        )),
        Some(true) => Some(tf("“{}” is already withdrawn: it is in the Withdrawn list above.", &[&id])),
        Some(false) => None,
    };
    let wrong_reason =
        (reason.chars().count() < 10).then(|| t("Write at least 10 characters: the author receives them."));
    if wrong_id.is_some() || wrong_reason.is_some() {
        let cases = app.db.run(|c| open_cases(c)).await?;
        let seen = Seen { hide: Hiding { repo, id, reason, wrong_id, wrong_reason }, ..Seen::default() };
        let page = screen(&app, &auth, Lead::Nothing, cases, &seen).await?;
        return Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response());
    }
    crate::hiding::mark(&app, &auth, &repo, &id, &reason, true).await?;
    Ok(told("/mod#withdrawn", t("The wallpaper was taken away from the catalog.")))
}

async fn refuse(app: &Arc<App>, auth: &Auth, block: Blocking) -> Res<Response> {
    let cases = app.db.run(|c| open_cases(c)).await?;
    let seen = Seen { block, ..Seen::default() };
    let page = screen(app, auth, Lead::Nothing, cases, &seen).await?;
    Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
}
