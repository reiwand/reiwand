use crate::account::{Register, authenticate, create_user};
use crate::approval::{pending_device, user_code};
use crate::auth::Auth;
use crate::db::now;
use crate::error::Res;
use crate::frame::Frame;
use crate::lang::{Lang, current, since, t, tf, tm, word};
use crate::net::Client;
use crate::pages::{Next, local, start_session};
use crate::ui::{Kind, Row, Tone, button, button_named, field, fold, form_actions, notice, quiet_line, rows};
use crate::web::text;
use crate::{App, St};
use axum::extract::{Form, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use maud::{Markup, html};
use rusqlite::OptionalExtension;
use serde::Deserialize;

fn sign_in_form(app: &App, next: &str, handle: &str, wrong: Option<&str>) -> Markup {
    let raw = "wrong handle or password";
    let body = html! {
        form.form method="post" action="/login" {
            input type="hidden" name="next" value=(next);
            (field(t("Handle"), html! { input name="handle" autocomplete="username" required value=(handle); }, None, None))
            (field(t("Password"), html! {
                input type="password" name="password" autocomplete="current-password" required aria-invalid=[wrong.map(|_| "true")]; },
                None, wrong.map(|_| word(raw))))
            (form_actions(html! {
                (button(Kind::Primary, t("Sign in")))
            }))
            p.text { (t("No account yet?")) " " a href="/register" { (t("Register")) } }
            @if wrong.is_some() && current() != Lang::En {
                (fold(t("Details"), html! { p { code.fact { "401 Unauthorized: " (raw) } } }, false))
            }
        }
    };
    page_in_entry(app, "/login", t("Sign in"), body)
}

fn page_in_entry(app: &App, current: &str, title: &str, body: Markup) -> Markup {
    let frame = Frame::new(title).line(quiet_line(&app.cfg.name));
    crate::layout::page_in(app, None, frame, current, body)
}

pub async fn login_page(State(app): St, auth: Option<Auth>, Query(n): Query<Next>) -> Response {
    let next = wanted(&n.next);
    match auth {
        Some(auth) if next != "/" && !next.is_empty() => {
            (StatusCode::FORBIDDEN, refused(&app, &auth, next)).into_response()
        }
        _ => sign_in_form(&app, next, "", None).into_response(),
    }
}

/// A signed-in account sent to a page its role does not open: it stays signed in and is told so.
fn refused(app: &App, auth: &Auth, next: &str) -> Markup {
    let (title, why) = match next.starts_with("/mod") {
        true => (
            t("This part is for moderation"),
            t("Only moderators and administrators review uploads and reports here."),
        ),
        false => (
            t("This part is for administration"),
            t("Only administrators manage the server, its repositories and its people here."),
        ),
    };
    let body = html! {
        (notice(Tone::Warn, title, html! {
            p { (tf("You are signed in as {} ({}).", &[&auth.handle, &word(auth.role.name())])) " " (why) }
        }, None))
        p.text { a href="/account" { (t("Your account")) } " · " a href="/" { (t("Explore repositories")) } }
    };
    crate::layout::page_in(app, Some(auth), Frame::new(title), "", body)
}

#[derive(Deserialize)]
pub struct Credentials {
    handle: String,
    password: String,
    #[serde(default)]
    next: String,
}

fn wanted(next: &str) -> &str {
    if next.is_empty() { "" } else { local(next) }
}

async fn workplace(app: &App, user: i64) -> Res<String> {
    let sql = "SELECT role FROM users WHERE id = ?1";
    let role = app.db.run(move |c| crate::db::one::<String>(c, sql, [user])).await?;
    Ok(match role.as_deref() {
        Some("admin") => "/admin",
        Some("moderator") => "/mod",
        _ => "/account",
    }
    .to_string())
}

pub async fn login(State(app): St, client: Client, Form(f): Form<Credentials>) -> Res<Response> {
    match authenticate(&app, &client, &f.handle, f.password).await {
        Ok(user) if f.next.is_empty() => start_session(&app, user, &workplace(&app, user).await?).await,
        Ok(user) => start_session(&app, user, &f.next).await,
        Err(problem) if problem.status == StatusCode::UNAUTHORIZED => {
            let form = sign_in_form(&app, wanted(&f.next), f.handle.trim(), Some("wrong"));
            Ok((StatusCode::UNAUTHORIZED, form).into_response())
        }
        Err(problem) => Err(problem),
    }
}

/// What is wrong with the invitation of a sign-up link, said before anyone fills the form.
async fn invitation(app: &App, code: &str) -> Res<Option<String>> {
    if code.trim().is_empty() {
        return Ok(None);
    }
    let key = crate::creds::digest(code.trim());
    let sql = "SELECT uses_left, expires_at FROM invites WHERE code_hash = ?1";
    let found = app
        .db
        .run(move |c| {
            Ok(c.query_row(sql, [key], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))).optional()?)
        })
        .await?;
    Ok(match found {
        None => {
            Some(t("This invitation code does not exist. Check that you copied the whole link.").to_string())
        }
        Some((0, _)) => {
            Some(t("This invitation was already used. Ask whoever sent it for a new one.").to_string())
        }
        Some((_, until)) if until <= now() => Some(tf(
            "This invitation expired on {}. Ask whoever sent it for a new one.",
            &[&crate::units::date(until)],
        )),
        Some(_) => None,
    })
}

pub async fn register_page(State(app): St, Query(n): Query<Next>) -> Res<Markup> {
    let wrong = invitation(&app, &n.invite).await?;
    let closed = app.settings().registration != crate::config::Registration::Open;
    if let (Some(why), true) = (&wrong, closed) {
        let body = html! {
            (notice(Tone::Warn, t("This invitation no longer works"), html! { p { (why) } }, None))
            p.text { (t("Already have an account?")) " " a href="/login" { (t("Sign in")) } }
        };
        return Ok(page_in_entry(&app, "", t("Create an account"), body));
    }
    let code = if wrong.is_some() { "" } else { n.invite.as_str() };
    let body = html! {
        @if let Some(why) = &wrong { (notice(Tone::Warn, t("This invitation no longer works"), html! { p { (why) } }, None)) }
        form.form method="post" action="/register" {
            (field(t("Handle"), html! {
                input name="handle" autocomplete="username" required minlength="3" maxlength="32"; },
                Some(t("3 to 32 characters.")), None))
            (field(t("Password"), html! {
                input type="password" name="password" autocomplete="new-password" required minlength="10"; },
                Some(t("10 characters or more.")), None))
            (field(t("Invitation code"), html! { input name="invite" value=(code) autocomplete="off"; },
                Some(t("It comes filled in if you opened the invitation link.")), None))
            p.text { (tm("By creating the account you accept the {}. Read the {} too.", &[
                html! { a href="/legal/terms" { (t("terms")) } },
                html! { a href="/legal/privacy" { (t("privacy notice")) } },
            ])) }
            (form_actions(button(Kind::Primary, t("Create account"))))
        }
    };
    Ok(page_in_entry(&app, "", t("Create an account"), body))
}

pub async fn register(State(app): St, client: Client, Form(r): Form<Register>) -> Res<Response> {
    let user = create_user(&app, &client, r).await?;
    start_session(&app, user, "/account").await
}

pub async fn link(State(app): St, auth: Option<Auth>, Query(n): Query<Next>) -> Response {
    let code: String = n.code.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    let Some(auth) = auth else {
        return Redirect::to(&format!("/login?next=/link%3Fcode%3D{code}")).into_response();
    };
    let pending = match user_code(&code) {
        Ok(key) => app.db.run(move |c| pending_device(c, &key)).await.ok(),
        Err(_) => None,
    };
    let warning = notice(
        Tone::Warn,
        t("Approve only a code that your own new device shows on its screen."),
        html! { p.text { (t("Someone who sends you a code or a link is trying to get into your account.")) } },
        None,
    );
    let body = html! {
        (warning)
        @if let Some(d) = &pending {
            section.section aria-labelledby="ask" {
                h2 #ask { (t("A device asks to sign in")) }
                (rows(vec![
                    Row::new(html! { (t("Code")) }).value(html! { code.fact { (code) } }),
                    Row::new(html! { (t("Platform")) }).value(html! { (text(d, "platform")) }),
                    Row::new(html! { (t("Software")) }).value(html! {
                        (d["client"].as_str().filter(|c| !c.is_empty()).unwrap_or(t("not given"))) }),
                    Row::new(html! { (t("Requested")) }).value(html! {
                        (since((now() - d["requested_at"].as_i64().unwrap_or_default()) / 1000)) }),
                ], true))
                form.actions method="post" action="/api/v1/auth/device/approve?back=/account" {
                    input type="hidden" name="user_code" value=(code);
                    (button_named(Kind::Primary, "approve", "true", t("This is my device: approve")))
                    (button_named(Kind::Plain, "approve", "false", t("Deny")))
                }
            }
        } @else {
            form.form method="get" action="/link" {
                (field(t("Code shown on the new device"), html! {
                    input name="code" value=(code) autocomplete="off" required; }, None,
                    (!code.is_empty()).then(|| t("No device waits for this code: it is wrong, used or expired."))))
                (form_actions(button(Kind::Primary, t("Look up"))))
            }
        }
    };
    let frame = Frame::new(t("Link a device"))
        .line(quiet_line(t("For the app or phone you want to add to your account")));
    crate::layout::page_in(&app, Some(&auth), frame, "/account", body).into_response()
}
