use crate::App;
use crate::auth::{Auth, Role};
use crate::lang::{t, tm};
use crate::ui::{Kind, Row, button, checkbox, field, fold, form_actions, rows, subheading};
use crate::web::text;
use maud::{Markup, html};
use serde_json::Value;

fn drop(path: String) -> Markup {
    html! { form method="post" action={ (path) "?_method=DELETE&back=/account" } { (button(Kind::Danger, t("Remove"))) } }
}

fn scopes(role: Role) -> Markup {
    let mut all = vec![
        ("catalog:read", t("Read the catalog, also of private repositories"), true),
        ("upload", t("Upload wallpapers"), true),
        ("account", t("Change your account"), false),
    ];
    if role >= Role::Moderator {
        all.push(("mod", t("Review: decide on cases; lasts at most 90 days"), false));
    }
    if role >= Role::Admin {
        all.push(("admin", t("Administer the server; lasts at most 90 days"), false));
    }
    html! {
        fieldset.field {
            legend.label { (t("What it may do")) }
            @for (scope, said, on) in all {
                (checkbox(html! { input type="checkbox" name={ "scope:" (scope) } value="on" checked[on]; }, said, None))
            }
        }
    }
}

fn tokens(list: &[Value], role: Role) -> Markup {
    let items: Vec<Row> = list
        .iter()
        .map(|k| {
            let row =
                Row::new(html! { (text(k, "name")) }).value(html! { code.fact { (text(k, "scopes")) } });
            match k["device_id"].is_null() {
                true => row.action(drop(format!("/api/v1/me/tokens/{}", k["id"]))),
                false => row,
            }
        })
        .collect();
    html! {
        (subheading(t("Access tokens")))
        (rows(items, true))
        form.form method="post" action="/api/v1/me/tokens?back=/account" {
            (field(t("Name"), html! { input name="name" required maxlength="64"; }, None, None))
            (scopes(role))
            (field(t("Days"), html! { input type="number" name="days" min="1" max="365" value="30"; }, None, None))
            (form_actions(button(Kind::Plain, t("Create token"))))
        }
    }
}

fn keys(app: &App, author: i64, list: &[Value]) -> Markup {
    let items: Vec<Row> = list
        .iter()
        .map(|k| {
            Row::new(html! { (t("Key")) })
                .value(html! { code.fact { (text(k, "fingerprint")) } })
                .action(drop(format!("/api/v1/me/author-keys/{}", text(k, "fingerprint"))))
        })
        .collect();
    html! {
        (subheading(t("Author keys")))
        @if app.repos.first().online() {
            p.text { (tm("Public minisign keys that sign your packages. Clients trust the key that signed the first \
                version they installed of each package, so a new key needs a rotation signed by the old \
                one: {}", &[html! { code { "reiwand-ctl pack rotate-key OLD.key NEW.pub --author " (crate::repo::author(author)) } }])) }
        } @else {
            p.text { (t("Public minisign keys that sign your packages. The repository root must list them too.")) }
        }
        (rows(items, true))
        form.form method="post" action="/api/v1/me/author-keys?back=/account" {
            (field(t("Public key"), html! { input name="public_key" required; }, None, None))
            (form_actions(button(Kind::Plain, t("Add key"))))
        }
        @if app.repos.first().online() {
            form.form method="post" action="/api/v1/me/author-keys/rotate?back=/account" {
                (field(t("Old key fingerprint"), html! { input name="from" required pattern="[0-9a-f]{64}"; }, None, None))
                (field(t("New public key"), html! { input name="public_key" required; }, None, None))
                (field(t("Rotation signature"), html! { textarea name="signature" rows="4" required {} }, None, None))
                (form_actions(button(Kind::Plain, t("Rotate to the new key"))))
            }
        }
    }
}

pub fn advanced(app: &App, auth: &Auth, tokens_list: &[Value], keys_list: &[Value]) -> Markup {
    let inside = html! { (tokens(tokens_list, auth.role)) (keys(app, auth.user, keys_list)) };
    html! {
        div.section { (fold(t("Advanced"), inside, true)) }
    }
}
