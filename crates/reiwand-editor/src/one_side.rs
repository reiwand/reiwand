use crate::inspect::Field;
use crate::ops::Op;
use serde_json::{Value, json};

fn listen(pointer: &str, field: &str) -> Option<String> {
    let entry = pointer.strip_suffix(field)?.strip_suffix('/')?;
    let n = entry.strip_prefix("/scene/listens/")?;
    n.parse::<usize>().ok().map(|_| entry.to_string())
}

pub(crate) fn options(doc: &Value, f: &mut Field) {
    let Some(entry) = listen(&f.pointer, "channel") else { return };
    if doc.pointer(&format!("{entry}/analysis")) == Some(&json!("blocks")) {
        f.options.retain(|o| o != "average");
    }
}

pub(crate) fn step(doc: &Value, done: &[Op]) -> Option<Op> {
    let entry = done.iter().find_map(|op| match op {
        Op::Add { path, value } | Op::Replace { path, value } if value == "blocks" => {
            listen(path, "analysis")
        }
        _ => None,
    })?;
    let channel = format!("{entry}/channel");
    let touched = done.iter().any(|op| op.paths().contains(&channel.as_str()));
    let average = doc.pointer(&channel) == Some(&json!("average"));
    (average && !touched).then(|| Op::Replace { path: channel, value: json!("left") })
}
