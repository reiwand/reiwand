//! Sign-up: the form, the state of its invitation and what was typed after a refusal.

use crate::account::{Register, create_user};
use crate::entry::page_in_entry;
use crate::error::Res;
use crate::lang::{t, tm};
use crate::net::Client;
use crate::pages::{Next, start_session};
use crate::ui::{Kind, Tone, button, field, form_actions, notice};
use crate::{App, St};
use axum::extract::{Form, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use maud::{Markup, html};

pub async fn register_page(State(app): St, Query(n): Query<Next>) -> Res<Markup> {
    let wrong = crate::invitation::wrong(&app, &n.invite).await?;
    let closed = app.settings().registration != crate::config::Registration::Open;
    if let (Some(why), true) = (&wrong, closed) {
        let body = html! {
            (notice(Tone::Warn, t("This invitation no longer works"), html! { p { (why) } }, None))
            p.text { (t("Already have an account?")) " " a href="/login" { (t("Sign in")) } }
        };
        return Ok(page_in_entry(&app, "", t("Create an account"), body));
    }
    let code = if wrong.is_some() { "" } else { n.invite.as_str() };
    let above = wrong
        .map(|why| notice(Tone::Warn, t("This invitation no longer works"), html! { p { (why) } }, None));
    Ok(register_form(&app, above, "", code, None))
}

/// The sign-up form, with what was typed and the reason under its field after a refusal.
fn register_form(
    app: &App,
    above: Option<Markup>,
    handle: &str,
    code: &str,
    bad: Option<(&str, &str)>,
) -> Markup {
    let said = |name: &str| bad.filter(|(field, _)| *field == name).map(|(_, why)| why);
    let body = html! {
        @if let Some(above) = above { (above) }
        @if let Some(("", why)) = bad { (notice(Tone::Bad, why, html! {}, None)) }
        form.form method="post" action="/register" {
            (field(t("Handle"), html! {
                input name="handle" autocomplete="username" required minlength="3" maxlength="32" value=(handle)
                    aria-invalid=[said("handle").map(|_| "true")]; },
                Some(t("3 to 32 characters.")), said("handle")))
            (field(t("Password"), html! {
                input type="password" name="password" autocomplete="new-password" required minlength="10"
                    aria-invalid=[said("password").map(|_| "true")]; },
                Some(t("10 characters or more.")), said("password")))
            (field(t("Invitation code"), html! { input name="invite" value=(code) autocomplete="off"
                    aria-invalid=[said("invite").map(|_| "true")]; },
                Some(t("It comes filled in if you opened the invitation link.")), said("invite")))
            p.text { (tm("By creating the account you accept the {}. Read the {} too.", &[
                html! { a href="/legal/terms" { (t("terms")) } },
                html! { a href="/legal/privacy" { (t("privacy notice")) } },
            ])) }
            (form_actions(button(Kind::Primary, t("Create account"))))
        }
    };
    page_in_entry(app, "", t("Create an account"), body)
}

pub async fn register(State(app): St, client: Client, Form(r): Form<Register>) -> Res<Response> {
    let (handle, code) = (r.handle.trim().to_string(), r.invite.trim().to_string());
    match create_user(&app, &client, r).await {
        Ok(user) => start_session(&app, user, "/account").await,
        Err(problem)
            if problem.status.is_client_error() && problem.status != StatusCode::TOO_MANY_REQUESTS =>
        {
            let field = ["handle", "password", "invite"]
                .into_iter()
                .find(|f| {
                    problem.detail.starts_with(&format!("{f}:"))
                        || (*f == "handle" && problem.code == "conflict")
                })
                .unwrap_or("");
            let said = crate::result::in_words(&problem.detail, problem.status);
            let form = register_form(&app, None, &handle, &code, Some((field, &said)));
            Ok((problem.status, form).into_response())
        }
        Err(problem) => Err(problem),
    }
}
