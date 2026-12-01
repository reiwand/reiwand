use super::put;
use crate::ops::{Op, set};
use anyhow::{Result, ensure};
use reiwand_core::message::said;
use reiwand_scene::BirthsEnd;
use serde_json::{Value, json};
use std::path::Path;

const COLUMNS: [&str; 15] = [
    "time",
    "offset_x",
    "offset_y",
    "velocity_x",
    "velocity_y",
    "size",
    "life",
    "rotation",
    "spin",
    "frame",
    "red",
    "green",
    "blue",
    "alpha",
    "random",
];

fn read(dir: &Path, file: &str) -> Result<Vec<[f64; 15]>> {
    let path = dir.join(file);
    let text = std::fs::read_to_string(&path)
        .map_err(|e| anyhow::anyhow!(said("editor.births_read", "cannot read %1: %2", &[&file, &e])))?;
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let head: Vec<&str> = lines.next().unwrap_or_default().split(',').map(str::trim).collect();
    let place = COLUMNS.map(|c| head.iter().position(|h| *h == c));
    if let Some(k) = place.iter().position(Option::is_none) {
        anyhow::bail!(said("editor.births_column", "%1 has no column %2", &[&file, &COLUMNS[k]]));
    }
    let mut rows = Vec::new();
    for (n, line) in lines.enumerate() {
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        let mut row = [0.0; 15];
        for (k, at) in place.iter().enumerate() {
            let cell = at.and_then(|i| cells.get(i)).and_then(|c| c.parse::<f64>().ok());
            let bad = || {
                said(
                    "editor.births_cell",
                    "line %1 of %2 has no number for %3",
                    &[&(n + 2), &file, &COLUMNS[k]],
                )
            };
            row[k] = cell.filter(|v| v.is_finite()).ok_or_else(|| anyhow::anyhow!(bad()))?;
        }
        rows.push(row);
    }
    ensure!(!rows.is_empty(), said("editor.births_empty", "%1 has no births", &[&file]));
    Ok(rows)
}

fn table(rows: &[[f64; 15]], end: BirthsEnd, period: f64) -> Value {
    let col = |k: usize| rows.iter().map(|r| json!(r[k])).collect::<Vec<_>>();
    let pair = |k: usize| rows.iter().map(|r| json!([r[k], r[k + 1]])).collect::<Vec<_>>();
    json!({ "end": end, "period": period, "time": col(0), "offset": pair(1), "velocity": pair(3), "size": col(5),
        "life": col(6), "rotation": col(7), "spin": col(8), "frame": col(9),
        "color": rows.iter().map(|r| json!([r[10], r[11], r[12]])).collect::<Vec<_>>(),
        "alpha": col(13), "random": col(14) })
}

pub(super) fn births(
    (dir, doc): (&Path, &Value),
    sys: &str,
    emitter: usize,
    (file, end, period): (Option<&str>, Option<BirthsEnd>, Option<f64>),
) -> Result<Vec<Op>> {
    let at = format!("{sys}/emitters/{emitter}");
    ensure!(
        doc.pointer(&at).is_some(),
        said("editor.no_emitter", "the system has no emitter %1", &[&emitter])
    );
    let Some(file) = file else {
        let Some(end) = end else { return Ok(set(doc, &format!("{at}/births"), json!("engine"))) };
        let table = doc.pointer(&format!("{at}/births")).is_some_and(Value::is_object);
        ensure!(table, said("editor.births_none", "the emitter has no table of births", &[]));
        let period = if end == BirthsEnd::Stop { 0.0 } else { period.unwrap_or(0.0) };
        let mut ops = set(doc, &format!("{at}/births/end"), json!(end));
        ops.extend(set(doc, &format!("{at}/births/period"), json!(period)));
        return Ok(ops);
    };
    let shape = doc.pointer(&format!("{at}/shape/point"));
    ensure!(shape.is_some(), said("editor.births_point", "only an emitter at a point can carry births", &[]));
    let rows = read(dir, file)?;
    let end = end.unwrap_or(BirthsEnd::Stop);
    let period = if end == BirthsEnd::Stop { 0.0 } else { period.unwrap_or(0.0) };
    let mut ops = set(doc, &format!("{at}/births"), table(&rows, end, period));
    let still = [
        ("rate", json!(0.0)),
        ("bursts", json!([])),
        ("duration", Value::Null),
        ("audio_gate", json!(false)),
    ];
    still.into_iter().for_each(|(k, v)| ops.extend(set(doc, &format!("{at}/{k}"), v)));
    ["periodic", "max_per_step"].into_iter().for_each(|k| ops.extend(put(doc, &format!("{at}/{k}"), None)));
    Ok(ops)
}
