use crate::meta::facts_of;
use reiwand_core::message::{Message, said};
use reiwand_format::features::{check, lacks, notes, playable};
use reiwand_format::{Error, Facts, Manifest, Platform};
use serde::Serialize;
use serde_json::Value;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Problem {
    pub pointer: String,
    pub message: String,
    pub warning: bool,
    pub said: Message,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<Value>,
}

pub(crate) fn problem(pointer: impl Into<String>, said: Message) -> Problem {
    Problem { pointer: pointer.into(), message: said.to_string(), warning: false, said, fix: None }
}

pub(crate) fn warning(pointer: impl Into<String>, said: Message) -> Problem {
    Problem { warning: true, ..problem(pointer, said) }
}

pub(crate) fn manifest_problem(e: Error) -> Problem {
    match &e {
        Error::Invalid { field, reason } => {
            let pointer = format!("/manifest/{}", field.split('.').collect::<Vec<_>>().join("/"));
            problem(pointer, reason.put(said("editor.field", "%1: %2", &[field, reason]), 2))
        }
        e => problem("/manifest", e.message()),
    }
}

fn at(field: &str) -> String {
    if let Some(path) =
        field.split(' ').next().map(|p| p.trim_end_matches(':')).filter(|p| p.starts_with("/layers/"))
    {
        return format!("/scene{path}");
    }
    match field {
        f if f.starts_with("inputs") => "/manifest/inputs",
        f if f.starts_with("the scene costs") => "/scene/layers",
        f if f.starts_with("the particles of") => "/particles",
        _ => "/manifest/requires/features",
    }
    .into()
}

pub fn problems(doc: &Value, dir: Option<&Path>) -> Vec<Problem> {
    let Some((manifest, found)) = facts_of(doc, dir) else { return Vec::new() };
    let mut out: Vec<Problem> = check(&manifest, &found)
        .err()
        .into_iter()
        .map(|e| match e {
            Error::Invalid { field, reason } => Problem {
                warning: field != "inputs",
                ..problem(at(&field), reason.put(said("editor.field", "%1: %2", &[&field, &reason]), 2))
            },
            e => problem("/manifest", e.message()),
        })
        .collect();
    out.extend(crate::copying::restricted(&manifest).into_iter().map(|m| warning("/manifest/origin", m)));
    out.extend(dir.map(|d| crate::credits::gaps(d, doc)).unwrap_or_default());
    out.extend(dir.and_then(|d| crate::flashes::suggestion(d, doc)));
    let unread = dir.map(|d| manifest.unread_texts(reiwand_format::locale_names(d))).unwrap_or_default();
    let unread = unread.into_iter().map(|n| said("format.note", "%1", &[&n]));
    let notes = notes(&manifest, &found).into_iter().chain(unread);
    out.extend(notes.map(|note| warning(at(&note.to_string()), turned(note))));
    out.extend(verdicts(&manifest, &found).into_iter().map(|v| warning("/manifest/requires/features", v)));
    out
}

fn turned(note: Message) -> Message {
    let text = note.to_string();
    match text.split_once(": `invert` ") {
        Some((path, _)) => {
            said("editor.invert_text", "%1: Turn around does nothing on a text, so it is left out", &[&path])
        }
        None => note,
    }
}

pub fn verdicts(manifest: &Manifest, found: &Facts) -> Vec<Message> {
    let verdict = |p: Platform| match (playable(manifest, found, p), lacks(p.name(), &found.features)) {
        (Err(e), _) => Some(said("editor.refused", "%1: refused: %2", &[&p.name(), &e]).with(2, e.message())),
        (Ok(()), without) if !without.is_empty() => {
            Some(said("editor.plays_without", "%1: plays without %2", &[&p.name(), &without.join(", ")]))
        }
        _ => None,
    };
    Platform::ALL.into_iter().filter_map(verdict).collect()
}

pub fn told(error: &anyhow::Error) -> String {
    told_with(error, &reiwand_core::message::tr)
}

pub fn known(e: &(dyn std::error::Error + 'static)) -> Option<Message> {
    let message = e.downcast_ref::<Message>().cloned();
    let message = message.or_else(|| e.downcast_ref::<Error>().map(Error::message));
    message.or_else(|| e.downcast_ref::<reiwand_scene::Issue>().map(reiwand_scene::Issue::message))
}

pub fn told_with(error: &anyhow::Error, tr: &dyn Fn(&str) -> String) -> String {
    let one = |e: &(dyn std::error::Error + 'static)| known(e).map_or_else(|| e.to_string(), |m| m.told(tr));
    error.chain().map(one).fold(String::new(), |all, next| match all.is_empty() {
        true => next,
        false if all.contains(&next) => all,
        false => format!("{all}: {next}"),
    })
}
