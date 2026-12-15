use crate::auth::{Auth, Role};
use crate::db::rows;
use crate::error::Res;
use crate::icons::icon;
use crate::lang::{t, tf, word};
use crate::mod_page::ago;
use crate::ui::{Row, empty, rows as list};
use crate::web::{page, text};
use crate::{Router, St};
use axum::extract::State;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use maud::{Markup, html};
use serde_json::Value;
use std::collections::HashMap;

const LOG: &str = "SELECT a.at, u.handle AS actor, a.action, a.subject, a.detail FROM audit a \
                   LEFT JOIN users u ON u.id = a.actor_id ORDER BY a.id DESC LIMIT 200";

pub fn routes() -> Router {
    Router::new().route("/admin/audit", get(screen))
}

fn set(detail: &str, key: &str) -> Option<String> {
    let rest = detail.split(&format!("{key}=")).nth(1)?;
    let value = rest.split_whitespace().next()?;
    let inner = value.strip_prefix("Some(")?.strip_suffix(')')?;
    Some(inner.trim_matches('"').to_string())
}

fn person(subject: &str, people: &HashMap<String, String>) -> String {
    let id = subject.rsplit('/').next().unwrap_or(subject);
    people.get(id).cloned().unwrap_or_else(|| subject.to_string())
}

fn account(detail: &str, who: &str) -> String {
    let mut said = Vec::new();
    if let Some(role) = set(detail, "role") {
        said.push(tf("changed the role of {} to {}", &[&who, &word(&role)]));
    }
    match set(detail, "status").as_deref() {
        Some("suspended") => said.push(tf("suspended {}", &[&who])),
        Some(_) => said.push(tf("reactivated {}", &[&who])),
        None => {}
    }
    if let Some(mib) = set(detail, "quota_mib").and_then(|m| m.parse::<f64>().ok()) {
        let gb = format!("{:.1}", mib / 1024.0).replace(".0", "");
        said.push(tf("gave {} {} GB of space", &[&who, &gb]));
    }
    if said.is_empty() { tf("changed the account of {}", &[&who]) } else { said.join("; ") }
}

struct Names {
    people: HashMap<String, String>,
    titles: HashMap<String, String>,
}

fn sentence(e: &Value, names: &Names) -> (String, String) {
    let (subject, detail, people) = (text(e, "subject"), text(e, "detail"), &names.people);
    let id = subject.split('@').next().unwrap_or(subject).rsplit('/').next().unwrap_or(subject);
    let thing = names.titles.get(id).map_or(id, String::as_str);
    let what = match text(e, "action") {
        "approve" => tf("published “{}”", &[&thing]),
        "reject" => tf("rejected “{}”", &[&thing]),
        "remove" | "hide" => tf("withdrew “{}”", &[&thing]),
        "revoke" => tf("revoked “{}”", &[&thing]),
        "restore" | "unhide" => tf("returned “{}” to the catalog", &[&thing]),
        "dismiss" => tf("dismissed the case of “{}”", &[&thing]),
        "list" => tf("showed “{}” in the catalog", &[&thing]),
        "unlist" => tf("took “{}” out of the catalog", &[&thing]),
        "withdraw" => tf("withdrew their wallpaper “{}”", &[&thing]),
        "delete-package" => tf("deleted the wallpaper “{}”", &[&thing]),
        "feature" => tf("featured “{}”", &[&thing]),
        "unfeature" => tf("stopped featuring “{}”", &[&thing]),
        "block" => t("blocked a file").to_string(),
        "unblock" => t("unblocked a file").to_string(),
        "invite" => t("made an invitation").to_string(),
        "edit-user" => account(detail, &person(subject, people)),
        "repo-rights" | "repo-member" | "repo-member-remove" => {
            tf("changed the rights of {}", &[&person(subject, people)])
        }
        "repo-create" => tf("created the repository {}", &[&subject]),
        "repo-delete" => tf("deleted the repository {}", &[&subject]),
        "repo-settings" => tf("changed who sees and publishes in {}", &[&subject]),
        other => tf("did “{}” on {}", &[&other, &subject]),
    };
    let quiet = ["edit-user", "repo-rights", "repo-member", "repo-settings", "invite", "list", "unlist"];
    let why = if quiet.contains(&text(e, "action")) { String::new() } else { detail.to_string() };
    (what, why)
}

fn entries(log: &[Value], names: &Names) -> Markup {
    let row = |e: &Value| {
        let (what, why) = sentence(e, names);
        let who = e["actor"].as_str().unwrap_or(t("the server"));
        let when = ago(e["at"].as_i64().unwrap_or(0));
        let line = if why.is_empty() { when } else { format!("{when} · {why}") };
        Row::new(html! { strong { (who) } " " (what) }).value(html! { (line) })
    };
    list(log.iter().map(row).collect(), false)
}

async fn screen(State(app): St, auth: Option<Auth>) -> Res<Response> {
    let Some(auth) = auth.filter(|a| a.role >= Role::Admin) else {
        return Ok(Redirect::to("/login?next=/admin/audit").into_response());
    };
    let titles = "SELECT package_id AS id, title, repo, version, sha256 FROM versions WHERE title IS NOT NULL ORDER BY id";
    let (log, users, titles) = app
        .db
        .run(move |c| {
            Ok((rows(c, LOG, [])?, rows(c, "SELECT id, handle FROM users", [])?, rows(c, titles, [])?))
        })
        .await?;
    let people = users.iter().map(|u| (u["id"].to_string(), text(u, "handle").to_string())).collect();
    let mut titles = titles;
    titles.iter_mut().for_each(|v| crate::naming::localize(&app, v));
    let titles = titles.iter().map(|v| (text(v, "id").to_string(), text(v, "title").to_string())).collect();
    let names = Names { people, titles };
    let body = html! {
        section.section {
            p.intro { (t("Who did what on this server, newest first: decisions, accounts, repositories and blocked files.")) }
            div.actions { a.button href="/api/v1/mod/audit" download="audit.json" { (icon("download-simple")) (t("Download")) } }
            @if log.is_empty() { (empty(t("Nothing yet."), html! { (t("Each decision and change of an administrator or a moderator shows here.")) })) }
            @else { (entries(&log, &names)) }
        }
    };
    Ok(page(&app, Some(&auth), "/admin", t("Audit log"), body).into_response())
}
