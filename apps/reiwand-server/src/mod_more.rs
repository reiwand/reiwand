use crate::lang::{t, tf};
use crate::mod_page::{Seen, ago};
use crate::ui::{Kind, Row, button, button_named, confirm, field, link_button, rows, subheading};
use crate::web::text;
use maud::{Markup, html};
use serde_json::Value;

pub fn key(h: &Value) -> String {
    match h["case"].as_i64() {
        Some(case) => format!("case-{case}"),
        None => format!("{}/{}", text(h, "repo"), text(h, "id")),
    }
}

fn title(h: &Value) -> &str {
    h["title"].as_str().unwrap_or(text(h, "id"))
}

fn asked(h: &Value) -> Markup {
    let ask = tf(
        "Return “{}” to the catalog? It shows in the catalog and in search again, and {} is told.",
        &[&title(h), &text(h, "owner")],
    );
    let buttons = html! {
        input type="hidden" name="key" value=(key(h));
        (button_named(Kind::Primary, "confirm", "true", t("Return to the catalog")))
        (link_button(Kind::Plain, "/mod#withdrawn", t("Cancel")))
    };
    confirm(&ask, t("Confirm"), "/mod/withdrawn", buttons)
}

pub fn withdrawn(items: &[Value], asking: Option<&str>) -> Markup {
    let row = |h: &Value| {
        let name = html! { a href={ "/r/" (text(h, "repo")) "/packages/" (text(h, "id")) } { (title(h)) } };
        let line = tf(
            "uploaded by {} · withdrawn {} · {}",
            &[&text(h, "owner"), &ago(h["hidden_at"].as_i64().unwrap_or(0)), &text(h, "reason")],
        );
        let href = format!("/mod?restore={}#withdrawn", key(h));
        let row = Row::new(name).value(html! { (line) });
        let row = match asking == Some(key(h).as_str()) {
            true => row.confirm(asked(h)).lit(),
            false => row.action(link_button(Kind::Plain, &href, t("Return to the catalog…"))),
        };
        match h["sha256"].as_str() {
            Some(sha) => row.thumb(format!("/media/{sha}.jpg")),
            None => row,
        }
    };
    html! { section.section #withdrawn {
        h2 { (t("Withdrawn")) }
        p.intro { (t("A withdrawn wallpaper leaves the catalog and search; whoever installed it keeps it with its updates.")) }
        @if items.is_empty() { p.text { (t("None.")) } } @else { (rows(items.iter().map(row).collect(), false)) }
    } }
}

fn hiding(repos: &[String], seen: &Seen) -> Markup {
    let h = &seen.hide;
    let id = html! { input name="id" required placeholder="org.example.dawn" value=(h.id) aria-invalid=[h.wrong_id.as_ref().map(|_| "true")]; };
    let why = html! { input name="reason" required minlength="10" value=(h.reason) aria-invalid=[h.wrong_reason.map(|_| "true")]; };
    let pick =
        html! { select name="repo" { @for r in repos { option value=(r) selected[*r == h.repo] { (r) } } } };
    html! {
        form.form method="post" action="/mod/hide" {
            @if repos.len() > 1 { (field(t("Repository"), pick, None, None)) }
            (field(t("Wallpaper identifier"), id, None, h.wrong_id.as_deref()))
            (field(t("Reason sent to the author"), why, Some(t("10 characters or more.")), h.wrong_reason))
            div { (button(Kind::Plain, t("Withdraw"))) }
        }
    }
}

pub fn more(repos: &[String], blocked: &[Value], seen: &Seen) -> Markup {
    let draft = &seen.block;
    let hide = &seen.hide;
    let open = seen.blocked.is_some()
        || draft.error.is_some()
        || hide.wrong_id.is_some()
        || hide.wrong_reason.is_some();
    let sha = html! { input name="sha256" required pattern="[0-9a-f]{64}" value=(draft.sha256) aria-invalid=[draft.error.map(|_| "true")]; };
    let why = html! { input name="reason" required value=(draft.reason); };
    html! { details.more.large.section #more open[open] {
        summary { (t("More")) " " span.help { (t("withdraw by identifier, blocked files")) } }
        div.more-body {
            (subheading(t("Withdraw a wallpaper by its identifier")))
            p.text { (t("For a wallpaper that did not arrive as a case.")) }
            (hiding(repos, seen))
            (subheading(t("Block a file")))
            p.text { (t("Stops that same file from being uploaded again, even if it is renamed.")) }
            form.form method="post" action="/mod/blocked" {
                (field(t("SHA-256 of the .wpak file"), sha, None, draft.error))
                (field(t("Reason"), why, None, None))
                div { (button(Kind::Plain, t("Block"))) }
            }
            (crate::mod_tools::list(blocked, seen.blocked.as_deref()))
        }
    } }
}
