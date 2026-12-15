use crate::App;
use crate::auth::{Auth, Role};
use crate::frame::{Frame, render};
use crate::lang::{t, tf};
use maud::{Markup, html};

fn link(href: &str, label: &str, lit: bool, exact: bool) -> Markup {
    let here = (lit && exact).then_some("page");
    html! { a href=(href) aria-current=[here] class=(if lit { "current" } else { "" }) { (label) } }
}

fn staff(current: &str) -> bool {
    current == "/mod" || current.starts_with("/admin")
}

pub fn nav(auth: Option<&Auth>, current: &str, sign_in: bool) -> Markup {
    let one = |href: &str, label: &str| link(href, label, href == current, true);
    html! {
        (one("/", t("Explore repositories")))
        @if let Some(a) = auth {
            (link("/account", &tf("Account ({})", &[&a.handle]), current == "/account", true))
            @if a.role >= Role::Admin { (link("/admin", t("Administration"), staff(current), false)) }
            @else if a.role >= Role::Moderator { (one("/mod", t("Review"))) }
            form method="post" action="/logout" { button { (t("Sign out")) } }
        } @else if sign_in {
            (one("/login", t("Sign in")))
        }
    }
}

pub fn sub(auth: Option<&Auth>, current: &str) -> Option<Markup> {
    let admin = auth.is_some_and(|a| a.role >= Role::Admin);
    if !admin || !staff(current) {
        return None;
    }
    let one = |href: &str, label: &str| link(href, label, href == current, true);
    Some(html! {
        (one("/admin", t("Health")))
        (one("/mod", t("Review")))
        (one("/admin/people", t("People")))
        (one("/admin/repos", t("Repositories")))
    })
}

pub fn page(app: &App, auth: Option<&Auth>, current: &str, title: &str, body: Markup) -> Markup {
    page_in(app, auth, Frame::new(title), current, body)
}

pub fn page_in(app: &App, auth: Option<&Auth>, frame: Frame, current: &str, body: Markup) -> Markup {
    render(app, nav(auth, current, true), sub(auth, current), frame, body)
}

pub fn setup_screen(app: &App, frame: Frame, body: Markup) -> Markup {
    render(app, nav(None, "", false), None, frame, body)
}

pub fn bare_page(app: &App, frame: Frame, body: Markup) -> Markup {
    render(app, html! {}, None, frame, body)
}

pub fn preview(src: &str, alt: &str, width: u32, mature: bool) -> Markup {
    html! {
        @if mature {
            label.veil {
                input type="checkbox" aria-label=(t("Show this mature preview"));
                img src=(src) alt=(alt) width=(width) loading="lazy";
                span { (t("Mature content: select to show the preview")) }
            }
        } @else {
            img src=(src) alt=(alt) width=(width) loading="lazy";
        }
    }
}
