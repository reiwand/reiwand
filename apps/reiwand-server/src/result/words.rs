//! A server answer said in the reader's words: the headline of a status, the reason of a
//! refusal under its field, and why an upload could not be read.

use crate::lang::{Lang, current, problem, t, word};
use crate::said::Said;
use axum::http::StatusCode;
use serde_json::Value;

pub(super) fn shown(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), String::from)
}

pub fn headline(status: StatusCode) -> &'static str {
    match status.as_u16() {
        401 => t("Sign in first"),
        403 => t("You are not allowed to do that"),
        404 => t("That does not exist"),
        409 => t("That clashes with what is already there"),
        429 => t("Too many tries: wait a moment"),
        500..=599 => t("The server failed"),
        _ => t("The server refused it"),
    }
}

fn split(detail: &str) -> (&str, &str) {
    match detail.split_once(": ") {
        Some((field, rest))
            if !field.is_empty() && field.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') =>
        {
            (field, rest)
        }
        _ => ("", detail),
    }
}

/// A refusal of the server said in the reader's words, for a form that shows it under its field.
pub fn in_words(detail: &str, status: StatusCode) -> String {
    refused(&serde_json::json!({ "detail": detail }), status).text
}

pub(super) fn refused(value: &Value, status: StatusCode) -> Said {
    let raw = shown(&value["detail"]);
    let (field, rest) = split(&raw);
    let worded = word(&raw);
    let text = match problem(&raw) {
        Some(said) => said.to_string(),
        None if worded != raw => worded.to_string(),
        None if current() == Lang::En && !rest.is_empty() => rest.to_string(),
        None => headline(status).to_string(),
    };
    Said { good: false, field: field.to_string(), text }
}

pub(super) fn unread(value: &Value) -> &'static str {
    unread_text(value["errors"][0].as_str().unwrap_or_default())
}

pub fn unread_text(first: &str) -> &'static str {
    if first.starts_with("invalid zip archive") {
        return t("The file is damaged or is not a .wpak package.");
    }
    problem(first).unwrap_or_else(|| t("Reiwand could not read that file as a wallpaper."))
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn a_reason_names_its_field() {
        assert_eq!(split("quota_mib: 0 or more"), ("quota_mib", "0 or more"));
        assert_eq!(split("the upload was cancelled"), ("", "the upload was cancelled"));
        assert_eq!(
            split("role, 1 to 1000 uses and 1 to 90 days"),
            ("", "role, 1 to 1000 uses and 1 to 90 days")
        );
    }
}
