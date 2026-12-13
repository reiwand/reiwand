use super::Param;
use std::hash::{DefaultHasher, Hash, Hasher};

pub const MAX_TABLE: usize = 256;

pub fn table_values(value: &Param) -> Option<Vec<f32>> {
    match value {
        Param::Table(list) => Some(list.clone()),
        Param::Vec2(pair) => Some(pair.to_vec()),
        Param::Number(n) => Some(vec![*n]),
        _ => None,
    }
}

pub fn table_fits(list: &[f32], size: usize) -> bool {
    list.len() == size && (1..=MAX_TABLE).contains(&size) && list.iter().all(|v| v.is_finite())
}

pub fn table_texels(list: &[f32]) -> Vec<[u8; 4]> {
    list.iter().take(MAX_TABLE).map(|v| v.to_le_bytes()).collect()
}

pub fn table_key(list: &[f32]) -> String {
    let mut h = DefaultHasher::new();
    table_texels(list).hash(&mut h);
    format!("table:{:016x}", h.finish())
}
