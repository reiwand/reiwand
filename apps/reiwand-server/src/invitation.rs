//! The state of the invitation in a sign-up link, read before the form is shown.

use crate::App;
use crate::db::now;
use crate::error::Res;
use crate::lang::{t, tf};
use rusqlite::OptionalExtension;

/// What is wrong with the invitation of a sign-up link, said before anyone fills the form.
pub async fn wrong(app: &App, code: &str) -> Res<Option<String>> {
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
        None => Some(
            t("This invitation expired or the link is not complete. Ask whoever sent it for a new one.")
                .to_string(),
        ),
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
