use crate::auth::Auth;
use crate::catalog::details;
use crate::error::Res;
use crate::lang::{t, tf, tm, word};
use crate::layout::preview;
use crate::ui::{Kind, Tone, fold, link_button, notice};
use crate::web::{page, text};
use maud::{Markup, PreEscaped, html};
use reiwand_format::markup;
use serde_json::Value;

/// When the wallpaper has no published version left because the moderators or its author took it
/// away, the moment they did.
fn gone(c: &rusqlite::Connection, repo: &str, id: &str) -> Res<Option<i64>> {
    let sql = "SELECT (SELECT COUNT(*) FROM versions WHERE repo = ?1 AND package_id = ?2 AND state = 'published') AS live, \
               (SELECT MAX(COALESCE(c.decided_at, v.created_at)) FROM versions v LEFT JOIN cases c ON c.version_id = v.id \
               AND c.decision IN ('remove', 'revoke') WHERE v.repo = ?1 AND v.package_id = ?2 \
               AND v.state IN ('removed', 'revoked')) AS at";
    let found = crate::db::rows(c, sql, [repo, id])?;
    let row = found.first();
    let live = row.and_then(|r| r["live"].as_i64()).unwrap_or(0);
    Ok(row.and_then(|r| r["at"].as_i64()).filter(|_| live == 0))
}

fn taken_away(app: &crate::App, auth: Option<&Auth>, at: i64) -> Markup {
    let body = html! {
        (notice(Tone::Warn, t("This wallpaper was taken out of the catalog"), html! {
            p { (tf("It was taken away on {}. It cannot be seen or installed from here any more.", &[&crate::units::date(at)])) }
        }, None))
        p { a href="/" { (t("Explore repositories")) } }
    };
    page(app, auth, "/", t("Wallpaper taken away"), body)
}

fn joined(value: &Value) -> String {
    value.as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")
}

pub async fn package(
    app: std::sync::Arc<crate::App>,
    auth: Option<Auth>,
    repo: String,
    id: String,
    ask: String,
) -> Res<Markup> {
    crate::access::read(&app, &repo, auth.as_ref()).await?;
    let (key, named, base) = (id.clone(), repo.clone(), format!("/r/{repo}"));
    let found = app
        .db
        .run(move |c| match gone(c, &named, &key)? {
            Some(at) => Ok(Err(at)),
            None => Ok(Ok(details(c, &named, &key)?)),
        })
        .await?;
    let (mut latest, versions) = match found {
        Ok(found) => found,
        Err(at) => return Ok(taken_away(&app, auth.as_ref(), at)),
    };
    crate::naming::localize(&app, &mut latest);
    let address = app.cfg.url(&base);
    let (title, owner) = (text(&latest, "title"), latest["owner"].as_str().unwrap_or(t("a deleted account")));
    let render = if latest["content"].is_null() { markup::verbatim } else { markup::html };
    let description = render(text(&latest, "description"));
    let body = html! {
        (preview(text(&latest, "thumbnail"), &tf("Preview of {}", &[&title]), 640, latest["content"] == "mature"))
        @if let Some(reason) = latest["hidden"].as_str() {
            (notice(Tone::Warn, t("Out of the catalog"), html! { p { (tm("The moderators took this wallpaper out of the catalog: {}", &[html! { (reason) }])) } }, None))
        }
        @if versions.iter().any(|v| v["listed"] == false) {
            p.text { (t("Unlisted: this wallpaper, or some of its versions, stays out of the catalog and search; \
                whoever has this link can see and install it. It is not private: it stays in the signed \
                repository files, which anyone can read.")) }
        }
        @if latest["photosensitive"] == true {
            (notice(Tone::Warn, t("Flashing lights"), html! { p { (t("This wallpaper has flashing lights or patterns that can affect people with \
                photosensitive epilepsy.")) } }, None))
        }
        (PreEscaped(description))
        div.actions {
            (link_button(Kind::Primary, &crate::explore::open_link(&address), t("Open in Reiwand")))
        }
        p.text { (tf("Adds «{}» to Reiwand; this wallpaper is there to install.", &[&repo])) }
        (crate::votes::ballot(&base, &id, &latest, auth.is_some()))
        dl {
            dt { (t("Type")) } dd { (word(text(&latest, "kind"))) }
            dt { (t("License")) } dd { (text(&latest, "license")) }
            dt { (t("Authors")) } dd { (joined(&latest["authors"])) }
            dt { (t("Tags")) } dd { (crate::naming::tags(&latest["tags"])) }
            dt { (t("Rating")) } dd { (word(latest["content"].as_str().unwrap_or("unrated"))) }
            dt { (t("Facets")) } dd { (crate::naming::facets(&latest["facets"])) }
            dt { (t("Uploaded by")) } dd { (owner) }
        }
        (fold(t("Details"), html! {
            dl {
                dt { (t("Package")) } dd { code { (id) } }
                dt { "SHA-256" } dd { code { (text(&latest, "sha256")) } }
            }
            p {
                a href=(text(&latest, "download")) { (tf("Download version {}", &[&text(&latest, "version")])) }
                " · " (t("or install it with a client that verifies the signed repository."))
            }
            h3 { (t("Versions")) }
            ul { @for v in &versions { li { a href=(text(v, "download")) { (text(v, "version")) } } } }
        }, false))
        h2 { (t("Report this wallpaper")) }
        form.form method="post" action={ "/api/v1" (base) "/packages/" (id) "/reports?back=" (base) "/packages/" (id) } {
            label { (t("Reason")) select name="category" {
                @for c in ["copyright", "illegal", "malware", "mature", "spam", "other"] {
                    option value=(c) { (word(c)) }
                }
            } }
            label { (t("Details")) textarea name="details" rows="3" maxlength="4000" {} }
            button { (t("Send report")) }
        }
        p.text {
            (tm("For legal notices with your contact details use the {}.", &[html! { a href="/legal/notice" { (t("notice form")) } }]))
        }
        (crate::package_tools::tools(auth.as_ref(), &repo, &id, &latest, &ask))
    };
    Ok(page(&app, auth.as_ref(), "/", title, body))
}
