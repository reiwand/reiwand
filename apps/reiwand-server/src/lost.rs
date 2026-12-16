use crate::App;
use crate::auth::Auth;
use crate::frame::Frame;
use crate::lang::{t, word};
use crate::layout::page_in;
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

pub async fn visitor(app: &std::sync::Arc<App>, heads: &axum::http::HeaderMap) -> Option<Auth> {
    let (mut asked, ()) = axum::http::Request::new(()).into_parts();
    asked.headers = heads.clone();
    <Auth as axum::extract::OptionalFromRequestParts<_>>::from_request_parts(&mut asked, app)
        .await
        .ok()
        .flatten()
}

pub fn respond(app: &App, auth: Option<&Auth>, mut parts: Parts, said: &Said, path: &str) -> Response {
    let page = page_in(app, auth, Frame::new(title(parts.status)), "", body(said, parts.status, path));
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
