use super::facts::Facts;
use super::mail::{Found, Mail};
use super::mail_row::{self, Asked};
use super::rows::{self, Line};
use crate::icons::icon;
use crate::lang::{count, since, t, tf, tm};
use crate::ui::{Kind, Row, Tone, copyable, empty, link_button, notice, rows as list, status};
use maud::{Markup, html};

pub struct Extras {
    pub repo_urls: Vec<(String, String)>,
    pub featured: i64,
    pub failed: Option<String>,
    pub advanced: bool,
    pub asked: Asked,
    pub tested: Option<String>,
}

pub fn lines(facts: &Facts, mail: &Found, asked: &Asked, failed: bool) -> Vec<(String, Line)> {
    let mut out = Vec::new();
    let mut put = |topic: &str, line: Line| out.push((topic.to_string(), line));
    if let Some(cert) = &facts.cert {
        put(t("the certificate"), rows::certificate(cert));
    }
    if let Some(sign) = &facts.sign {
        put(t("the signing"), rows::signature(sign, failed));
    }
    put(t("the backup"), rows::backup(facts.backup));
    if let Some(disk) = &facts.disk {
        put(t("the disk"), rows::disk(disk));
    }
    put(t("the mail"), mail_row::mail(mail, asked));
    let cases = count(facts.cases, "{} case to review", "{} cases to review");
    put(&cases, rows::cases(facts.cases, facts.reports, facts.last_report));
    put(t("the invitations"), rows::invites(facts.invites, facts.first_invite));
    out
}

fn named(lines: &[(String, Line)], tone: Tone) -> Option<String> {
    let names: Vec<&str> =
        lines.iter().filter(|(_, l)| l.tone == Some(tone)).map(|(n, _)| n.as_str()).collect();
    match names.as_slice() {
        [] => None,
        [one] => Some(one.to_string()),
        [rest @ .., last] => Some(tf("{} and {}", &[&rest.join(", "), last])),
    }
}

fn headline(facts: &Facts, lines: &[(String, Line)], failed: bool) -> Markup {
    let (bad, near) = (named(lines, Tone::Bad), named(lines, Tone::Warn));
    let published = facts.published.map(|p| since((crate::db::now() - p) / 1000));
    let tail = if facts.packages == 0 {
        let signed = since((crate::db::now() - facts.signed_at) / 1000);
        tf("no wallpapers yet · signed {}", &[&signed])
    } else {
        let mut parts = vec![count(facts.packages, "{} wallpaper", "{} wallpapers")];
        parts.extend(published.map(|p| tf("last published {}", &[&p])));
        parts.extend(facts.sign.as_ref().map(|s| tf("next signing {}", &[&since(-s.next_in)])));
        parts.join(" · ")
    };
    let (tone, text) = match (failed, bad, near) {
        (true, ..) => (Tone::Bad, t("The signing could not be done").to_string()),
        (_, None, None) if facts.packages == 0 => {
            (Tone::Good, t("Ready for the first wallpaper").to_string())
        }
        (_, None, None) => (Tone::Good, t("All in order").to_string()),
        (_, None, Some(n)) => (Tone::Warn, tf("To check: {}", &[&n])),
        (_, Some(b), None) => (Tone::Bad, tf("To fix: {}", &[&b])),
        (_, Some(b), Some(n)) => (Tone::Bad, tf("To fix: {}; to check: {}", &[&b, &n])),
    };
    html! { p.status-line { (status(tone, &text)) span.faint { (tail) } } }
}

fn failure(facts: &Facts, raw: &str) -> Markup {
    let seen = facts.published.map(|p| since((crate::db::now() - p) / 1000)).unwrap_or_default();
    let again =
        html! { form method="post" action="/admin/sign" { button.button.primary { (t("Sign again")) } } };
    let body = html! {
        p.text { (tf("Fix what the details say and try again. Meanwhile the apps keep seeing what was published {}.", &[&seen])) }
        details.more { summary { (t("Details")) } div.more-body { pre.fact { (raw) } } }
    };
    notice(Tone::Bad, t("The index could not be signed."), body, Some(again))
}

fn address(extras: &Extras) -> Markup {
    let many = extras.repo_urls.len() > 1;
    let title = if many { t("Repository addresses") } else { t("Repository address") };
    let help = if many {
        t("Paste one in Explore → Add a repository, in the app.")
    } else {
        t("Paste it in Explore → Add a repository, in the app.")
    };
    html! {
        section.section #address aria-labelledby="address-title" {
            h2 #address-title { (title) }
            p.text { (help) }
            @for (name, url) in &extras.repo_urls {
                @if many { h3.subtitle { (name) } }
                (copyable(url, t("Copy the address"), t("Copied")))
            }
            @if many { div.actions { (link_button(Kind::Link, "/admin/repos", t("Manage them in Repositories"))) } }
        }
    }
}

fn advanced(extras: &Extras) -> Markup {
    let download =
        html! { a.button href="/api/v1/admin/transparency" { (icon("download-simple")) (t("Download")) } };
    let items = vec![
        Row::new(html! { (t("Transparency report")) })
            .value(html! { (t("Notices and decisions, in a spreadsheet")) })
            .action(download),
        Row::new(html! { (t("Audit log")) })
            .value(html! { (t("Every moderation decision, with date and reason")) })
            .action(link_button(Kind::Plain, "/admin/audit", t("Open"))),
        Row::new(html! { (t("Repositories")) })
            .value(html! { (t("Create and manage the repositories this server hosts")) })
            .action(link_button(Kind::Plain, "/admin/repos", t("Open"))),
        Row::new(html! { (t("Featured wallpapers")) })
            .value(html! { (tf("{}, they are signed into the repository", &[&extras.featured])) })
            .action(link_button(Kind::Plain, "/admin/featured", t("Open"))),
    ];
    html! {
        details.more.large.section #advanced open[extras.advanced] {
            summary { (t("Advanced")) " " span.help { (t("logs and featured")) } }
            div.more-body {
                p.text { (tm("The space of each account is now in {}.", &[html! { a href="/admin/people#accounts" { (t("People")) } }])) }
                h3.subtitle { (t("Logs and featured")) }
                (list(items, false))
            }
        }
    }
}

pub fn render(facts: &Facts, mail: &Found, extras: &Extras) -> (Markup, Markup) {
    let found = lines(facts, mail, &extras.asked, extras.failed.is_some());
    let writes = match &mail.mail {
        Mail::NotSet => None,
        _ => mail.setup.as_ref().map(|s| s.to.clone()),
    };
    let line = headline(facts, &found, extras.failed.is_some());
    let items = found.into_iter().map(|(_, l)| l.row).collect();
    let body = html! {
        @if let Some(raw) = &extras.failed { (failure(facts, raw)) }
        @if let Some(to) = &extras.tested {
            (notice(Tone::Good, &tf("The test mail went out to {}.", &[to]), html! { p.text { (t("If it does not arrive in a few minutes, look in the spam folder of that address.")) } }, None))
        }
        @if facts.packages == 0 && extras.failed.is_none() {
            (empty(t("Everything is ready for the first wallpaper."), html! {
                (t("Upload it from the desktop app or from your Account page. For someone else to install what you publish, give them an invitation from People and the repository address on this page."))
            }))
            div.actions { (link_button(Kind::Primary, "/account", t("Upload a wallpaper"))) (link_button(Kind::Plain, "/admin/people", t("Go to People"))) }
        }
        section.section aria-labelledby="health" {
            h2 #health { (t("Health")) }
            (list(items, false))
            @if let Some(to) = &writes { p.intro { (tf("If a row turns red or has little time left, we write to {}.", &[to])) } }
        }
        @if !extras.repo_urls.is_empty() { (address(extras)) }
        (advanced(extras))
    };
    (line, body)
}
