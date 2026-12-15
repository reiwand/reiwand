use crate::App;
use crate::db::now;
use crate::frame::Frame;
use crate::lang::{Lang, current, problem, since, t, word};
use crate::layout::bare_page;
use crate::pages::local;
use crate::said::Said;
use crate::ui::{Kind, Row, Tone, copyable, empty, link_button, notice, rows, status_line};
use axum::body::{Body, to_bytes};
use axum::http::header::{self, HeaderValue};
use axum::http::{Method, StatusCode};
use axum::response::Response;
use maud::{Markup, html};
use serde_json::Value;

pub struct Asked<'a> {
    pub method: &'a Method,
    pub path: &'a str,
    pub form: bool,
    pub back: Option<&'a str>,
}

pub async fn screen(app: &App, response: Response, asked: Asked<'_>) -> Response {
    let kind = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let problem = kind.starts_with("application/problem+json");
    let done = asked.form
        && response.status().is_success()
        && (kind.starts_with("application/json") || response.status() == StatusCode::NO_CONTENT);
    if !problem && !done {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let value: Value =
        serde_json::from_slice(&to_bytes(body, 1 << 20).await.unwrap_or_default()).unwrap_or_default();
    let said = if problem {
        refused(&value, parts.status)
    } else if value["state"] == "failed" {
        Said { good: false, field: String::new(), text: unread(&value).to_string() }
    } else {
        Said { good: true, field: String::new(), text: told(asked.method, asked.path, &value).to_string() }
    };
    if asked.form
        && !value["token"].is_string()
        && let Some(back) = asked.back
    {
        let mut response = Response::new(Body::empty());
        *response.status_mut() = StatusCode::SEE_OTHER;
        let to = HeaderValue::from_str(local(back)).unwrap_or(HeaderValue::from_static("/"));
        response.headers_mut().insert(header::LOCATION, to);
        response.headers_mut().insert(header::SET_COOKIE, said.cookie());
        return response;
    }
    if problem && !asked.form && asked.method == Method::GET {
        return crate::lost::respond(app, parts, &said, asked.path);
    }
    let back = local(asked.back.unwrap_or("/"));
    let (title, line) = if said.good {
        (t("Done"), status_line(Tone::Good, t("It worked"), None))
    } else {
        (t("It did not work"), status_line(Tone::Bad, headline(parts.status), None))
    };
    let body = if value["token"].is_string() { token_made(&value, back) } else { plain(&said, back) };
    parts.status = if problem { parts.status } else { StatusCode::OK };
    parts.headers.remove(header::CONTENT_LENGTH);
    parts.headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    let page = bare_page(app, Frame::new(title).line(line), body);
    Response::from_parts(parts, Body::from(page.into_string()))
}

fn shown(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), String::from)
}

pub fn headline(status: StatusCode) -> &'static str {
    match status.as_u16() {
        401 => t("Sign in first"),
        403 => t("You are not allowed to do that"),
        404 => t("That does not exist"),
        409 => t("That clashes with what is already there"),
        429 => t("Too many tries: wait a moment"),
        500..=599 => t("The server failed"),
        _ => t("The server refused it"),
    }
}

fn split(detail: &str) -> (&str, &str) {
    match detail.split_once(": ") {
        Some((field, rest))
            if !field.is_empty() && field.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') =>
        {
            (field, rest)
        }
        _ => ("", detail),
    }
}

/// A refusal of the server said in the reader's words, for a form that shows it under its field.
pub fn in_words(detail: &str, status: StatusCode) -> String {
    refused(&serde_json::json!({ "detail": detail }), status).text
}

fn refused(value: &Value, status: StatusCode) -> Said {
    let raw = shown(&value["detail"]);
    let (field, rest) = split(&raw);
    let worded = word(&raw);
    let text = match problem(&raw) {
        Some(said) => said.to_string(),
        None if worded != raw => worded.to_string(),
        None if current() == Lang::En && !rest.is_empty() => rest.to_string(),
        None => headline(status).to_string(),
    };
    Said { good: false, field: field.to_string(), text }
}

fn unread(value: &Value) -> &'static str {
    unread_text(value["errors"][0].as_str().unwrap_or_default())
}

pub fn unread_text(first: &str) -> &'static str {
    if first.starts_with("invalid zip archive") {
        return t("The file is damaged or is not a .wpak package.");
    }
    problem(first).unwrap_or_else(|| t("Reiwand could not read that file as a wallpaper."))
}

fn told(method: &Method, path: &str, value: &Value) -> &'static str {
    let gone = method == Method::DELETE;
    let has = |part: &str| path.contains(part);
    match () {
        _ if path == "/upload" && value["state"] == "published" => t("Your wallpaper is published."),
        _ if path == "/upload" => t("Your wallpaper is uploaded and waits for review."),
        _ if has("/visibility") => t("Who sees it was changed."),
        _ if has("/me/password") => t("Your password was changed."),
        _ if has("/auth/device/approve") => t("The device is signed in."),
        _ if has("/me/devices/") => t("The device was signed out."),
        _ if has("/me/tokens") => t("The token was removed."),
        _ if has("/author-keys/rotate") => t("Your author key was changed."),
        _ if has("/author-keys") => t("Your author key was added."),
        _ if path == "/api/v1/me" && gone => t("Your account was deleted."),
        _ if has("/mod/blocklist") => t("The file is blocked: it cannot be uploaded again."),
        _ if has("/admin/repos/") && gone => t("The repository was deleted."),
        _ if has("/admin/repos/") => t("The repository was saved."),
        _ if has("/vote") => t("Your vote was counted."),
        _ if has("/reports") => t("The report was sent to moderation. Thank you."),
        _ if has("/admin/featured") && gone => t("The wallpaper is no longer featured."),
        _ if has("/admin/featured") => t("The wallpaper is featured."),
        _ if has("/mod/hidden") && gone => t("The wallpaper is back in the catalog."),
        _ if has("/mod/hidden") => t("The wallpaper was taken away from the catalog."),
        _ if has("/mod/removed") => t("The wallpaper was withdrawn."),
        _ if has("/packages/") && gone => t("The wallpaper was removed."),
        _ => t("It worked"),
    }
}

fn plain(said: &Said, back: &str) -> Markup {
    let tone = if said.good { Tone::Good } else { Tone::Bad };
    let title = if said.good { t("It worked") } else { t("The server refused it") };
    html! {
        div.result {
            (notice(tone, title, html! { p { (said.text) } }, Some(continue_button(back))))
        }
    }
}

fn token_made(value: &Value, back: &str) -> Markup {
    let ends = (value["expires_at"].as_i64().unwrap_or_default() - now()) / 1000;
    html! {
        div.result {
            (empty(t("Token created."), html! { (t("Copy it now: it is not shown again.")) }))
            (rows(vec![
                Row::new(html! { (t("Name")) }).value(html! { (shown(&value["name"])) }),
                Row::new(html! { (t("Token")) }).value(copyable(&shown(&value["token"]), t("Copy"), t("Copied"))),
                Row::new(html! { (t("Scopes")) }).value(html! { code.fact { (shown(&value["scopes"])) } }),
                Row::new(html! { (t("Expires")) }).value(html! { (since(-ends)) }),
            ], true))
            div.actions { (continue_button(back)) }
        }
    }
}

fn continue_button(back: &str) -> Markup {
    link_button(Kind::Primary, back, t("Continue"))
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn a_reason_names_its_field() {
        assert_eq!(split("quota_mib: 0 or more"), ("quota_mib", "0 or more"));
        assert_eq!(split("the upload was cancelled"), ("", "the upload was cancelled"));
        assert_eq!(
            split("role, 1 to 1000 uses and 1 to 90 days"),
            ("", "role, 1 to 1000 uses and 1 to 90 days")
        );
    }
}
