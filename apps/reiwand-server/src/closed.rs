use crate::App;
use crate::auth::Auth;
use crate::error::Res;
use crate::lang::{t, tf};
use crate::ui::{Kind, link_button};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use maud::html;

pub async fn guard(app: &App, auth: Option<&Auth>, repo: &str, path: &str) -> Res<Option<Response>> {
    let (name, who) = (repo.to_string(), auth.cloned());
    let rights = app.db.run(move |c| crate::access::rights(c, &name, who.as_ref())).await?;
    if rights.may_read {
        return Ok(None);
    }
    let Some(auth) = auth else {
        return Ok(Some(Redirect::to(&format!("/login?next={path}")).into_response()));
    };
    let shown = app.repos.get(repo).and_then(|r| r.title()).unwrap_or_else(|| repo.to_string());
    let body = html! {
        div.empty {
            p { (tf("Only the members of “{}” see it. Ask whoever runs this server to give your account access.", &[&shown])) }
        }
        div.actions {
            (link_button(Kind::Primary, "/", t("Explore repositories")))
            (link_button(Kind::Plain, "/account", t("Your account")))
        }
    };
    let page = crate::layout::page(app, Some(auth), "", t("This repository is private"), body);
    Ok(Some((StatusCode::FORBIDDEN, page).into_response()))
}
