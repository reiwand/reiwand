use icu_normalizer::DecomposingNormalizerBorrowed;
use rusqlite::functions::{Context, FunctionFlags};
use rusqlite::{Connection, Result};
use std::path::Path;

const NAMELESS: &str = "coalesce(s.kind = 'provider' AND i.title = file_stem(i.path), 0)";

pub(crate) fn install(db: &Connection) -> Result<()> {
    let flags = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC;
    db.create_scalar_function("folded", 1, flags, |call| Ok(folded(text(call)?)))?;
    db.create_scalar_function("file_stem", 1, flags, |call| {
        Ok(Path::new(text(call)?).file_stem().and_then(|stem| stem.to_str()).map(String::from))
    })?;
    db.create_scalar_function("shuffled", 2, flags, |call| Ok(shuffled(call.get(0)?, call.get(1)?)))
}

pub(crate) fn sort(value: &str) -> Option<String> {
    let (name, descending) = value.strip_suffix('-').map_or((value, false), |name| (name, true));
    let column = match name {
        "added" => "i.added_at".into(),
        "title" => format!("{NAMELESS}, iif({NAMELESS}, i.source_id, 0), folded(i.title)"),
        "rating" => "i.rating".into(),
        "used" => "i.used_at".into(),
        "random" => "random()".into(),
        _ => format!("shuffled(i.id, {})", name.strip_prefix("random:")?.parse::<u32>().ok()?),
    };
    Some(format!("{column} {}, i.id", if descending { "DESC" } else { "ASC" }))
}

fn text<'a>(call: &'a Context<'_>) -> Result<&'a str> {
    Ok(call.get_raw(0).as_str()?)
}

fn folded(title: &str) -> String {
    let lower = title.to_lowercase();
    let mut key = String::with_capacity(lower.len());
    for c in DecomposingNormalizerBorrowed::new_nfd().normalize_iter(lower.chars()) {
        match c {
            '\u{303}' if key.ends_with('n') => key.push(char::MAX),
            '\u{300}'..='\u{36f}' => {}
            c => key.push(c),
        }
    }
    key
}

fn shuffled(id: i64, seed: i64) -> i64 {
    let mixed = [(30, 0xbf58_476d_1ce4_e5b9), (27, 0x94d0_49bb_1331_11eb)]
        .iter()
        .fold((id ^ (seed << 32)) as u64 ^ 0x9e37_79b9_7f4a_7c15, |x, (shift, by): &(u32, u64)| {
            (x ^ (x >> shift)).wrapping_mul(*by)
        });
    (mixed ^ (mixed >> 31)) as i64
}
