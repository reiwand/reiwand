use crate::App;
use crate::frame::Frame;
use crate::lang::{t, word};
use crate::layout::bare_page;
use crate::pages::local;
use crate::result::headline;
use crate::said::Said;
use crate::ui::{Kind, link_button};
use axum::body::Body;
use axum::http::StatusCode;
use axum::http::header::{self, HeaderValue};
use axum::http::response::Parts;
use axum::response::Response;
use maud::{Markup, html};

pub fn respond(app: &App, mut parts: Parts, said: &Said, path: &str) -> Response {
    let page = bare_page(app, Frame::new(title(parts.status)), body(said, parts.status, path));
    parts.headers.remove(header::CONTENT_LENGTH);
    parts.headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    Response::from_parts(parts, Body::from(page.into_string()))
}

fn title(status: StatusCode) -> &'static str {
    match status.as_u16() {
        401 => t("Sign in to see this page"),
        403 => t("You may not see this page"),
        404 => t("This page does not exist"),
        500..=599 => t("The server failed"),
        _ => t("This page could not be shown"),
    }
}

fn body(said: &Said, status: StatusCode, path: &str) -> Markup {
    let plain = [headline(status), word("page not found"), t("The server refused it")];
    let more = !said.text.is_empty() && !plain.contains(&said.text.as_str());
    let first = if status == StatusCode::UNAUTHORIZED {
        link_button(Kind::Primary, &format!("/login?next={}", local(path)), t("Sign in"))
    } else {
        link_button(Kind::Primary, "/", t("Explore repositories"))
    };
    html! {
        @if more { p.text { (said.text) } }
        div.actions { (first) (link_button(Kind::Plain, "/account", t("Your account"))) }
    }
}
