use anyhow::{Result, ensure};
use reiwand_core::message::said;
use reiwand_scene::MAX_BIRTHS;
use serde_json::{Map, Value, json};

const KEYS: [&str; 13] = [
    "time",
    "offset",
    "velocity",
    "size",
    "life",
    "rotation",
    "spin",
    "frame",
    "color",
    "alpha",
    "random",
    "depth",
    "depth_speed",
];
const WIDTHS: [usize; 13] = [1, 2, 2, 1, 1, 1, 1, 1, 3, 1, 1, 1, 1];

fn numbers(v: &Value) -> Vec<f64> {
    match v {
        Value::Array(list) => list.iter().flat_map(numbers).collect(),
        other => other.as_f64().into_iter().collect(),
    }
}

fn same(a: &Map<String, Value>, b: &Map<String, Value>) -> bool {
    KEYS.iter().all(|k| numbers(&a[*k]) == numbers(&b[*k]))
}

pub(super) fn groups(table: &Value) -> Vec<Value> {
    let n = table["time"].as_array().map_or(0, Vec::len);
    let mut out: Vec<Map<String, Value>> = Vec::new();
    for k in 0..n {
        let row: Map<String, Value> =
            KEYS.iter().map(|key| (key.to_string(), table[*key][k].clone())).collect();
        match out.last_mut() {
            Some(last) if same(last, &row) => {
                let count = last["count"].as_u64().unwrap_or(1) + 1;
                last.insert("count".into(), json!(count));
            }
            _ => {
                let mut row = row;
                row.insert("count".into(), json!(1));
                out.push(row);
            }
        }
    }
    out.into_iter().map(Value::Object).collect()
}

pub(super) fn listed(system: &Value) -> Vec<Value> {
    let emitters = system["emitters"].as_array().into_iter().flatten().enumerate();
    let tables = emitters.filter(|(_, e)| e["births"].is_object());
    tables.map(|(k, e)| json!({ "emitter": k, "groups": groups(&e["births"]) })).collect()
}

fn row(group: &Value, n: usize) -> Result<[f64; 17]> {
    let mut row = [0.0; 17];
    let mut at = 0;
    for (key, width) in KEYS.iter().zip(WIDTHS) {
        let found = numbers(&group[*key]);
        let fits = found.len() == width && found.iter().all(|v| v.is_finite());
        ensure!(fits, said("editor.births_group", "group %1 has no number for %2", &[&n, key]));
        row[at..at + width].copy_from_slice(&found);
        at += width;
    }
    Ok(row)
}

pub(super) fn expand(groups: &[Value]) -> Result<Vec<[f64; 17]>> {
    let mut rows: Vec<(usize, [f64; 17], u64)> = Vec::new();
    for (k, g) in groups.iter().enumerate() {
        let count = g["count"].as_u64().unwrap_or(0);
        let fits = (1..=MAX_BIRTHS as u64).contains(&count);
        ensure!(
            fits,
            said("editor.births_count", "group %1 needs a count from 1 to %2", &[&(k + 1), &MAX_BIRTHS])
        );
        rows.push((k, row(g, k + 1)?, count));
    }
    rows.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]).then(a.0.cmp(&b.0)));
    let total: u64 = rows.iter().map(|r| r.2).sum();
    ensure!(total >= 1, said("editor.births_no_group", "the table has no group of births", &[]));
    ensure!(
        total <= MAX_BIRTHS as u64,
        said("editor.births_many", "%1 births are more than the %2 a table holds", &[&total, &MAX_BIRTHS])
    );
    Ok(rows.into_iter().flat_map(|(_, r, n)| std::iter::repeat_n(r, n as usize)).collect())
}
