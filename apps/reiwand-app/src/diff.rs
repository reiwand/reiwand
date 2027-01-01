use crate::grid::{Grid, Row};
use reiwand_core::model::ItemSummary;
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    Remove(usize, usize),
    Insert(usize, Vec<ItemSummary>),
    Move(usize, usize),
    Set(usize, Box<ItemSummary>),
}

impl Grid {
    pub fn plan(&self, items: Vec<ItemSummary>) -> Vec<Edit> {
        let keep: HashSet<&str> = items.iter().map(|i| i.uid.as_str()).collect();
        let mut rows: Vec<Option<&ItemSummary>> = self.rows.iter().map(|r| Some(&r.item)).collect();
        let (mut gone, mut i, count) = (Vec::new(), rows.len(), items.len());
        while i > 0 {
            let end = i;
            while i > 0 && rows[i - 1].is_some_and(|r| !keep.contains(r.uid.as_str())) {
                i -= 1;
            }
            if i < end {
                rows.drain(i..end);
                gone.push((i, end));
            } else {
                i -= 1;
            }
        }
        let mut edits = forward(gone);
        for (i, item) in items.into_iter().enumerate() {
            match rows[i..].iter().position(|r| r.is_some_and(|r| r.uid == item.uid)) {
                Some(0) => {}
                Some(j) => {
                    let row = rows.remove(i + j);
                    rows.insert(i, row);
                    edits.push(Edit::Move(i + j, i));
                }
                None => {
                    rows.insert(i, None);
                    match edits.last_mut() {
                        Some(Edit::Insert(at, list)) if *at + list.len() == i => list.push(item),
                        _ => edits.push(Edit::Insert(i, vec![item])),
                    }
                    continue;
                }
            }
            if rows[i].is_some_and(|row| *row != item) {
                edits.push(Edit::Set(i, Box::new(item)));
            }
        }
        if rows.len() > count {
            edits.push(Edit::Remove(count, rows.len()));
        }
        edits
    }

    pub fn apply(&mut self, edit: &Edit) {
        let cached = |item: &ItemSummary| {
            item.thumb.as_ref().filter(|_| self.size == 256).map(|p| p.display().to_string())
        };
        match edit {
            Edit::Remove(first, end) => _ = self.rows.drain(first..end),
            Edit::Insert(at, items) => {
                let rows: Vec<Row> = items
                    .iter()
                    .map(|item| Row {
                        thumb: cached(item),
                        selected: false,
                        stale: false,
                        item: item.clone(),
                    })
                    .collect();
                self.rows.splice(at..at, rows);
            }
            Edit::Move(from, to) => {
                let row = self.rows.remove(*from);
                self.rows.insert(*to, row);
            }
            Edit::Set(i, item) => {
                if let Some(thumb) = cached(item) {
                    (self.rows[*i].thumb, self.rows[*i].stale) = (Some(thumb), false);
                }
                self.rows[*i].item = item.as_ref().clone();
            }
        }
    }
}

pub fn steady(query: &str) -> bool {
    let sorts = query
        .split_whitespace()
        .filter_map(|t| t.to_ascii_lowercase().strip_prefix("sort:").map(String::from));
    sorts.into_iter().all(|s| ["added", "added-", "random"].contains(&s.as_str()) || s.starts_with("random:"))
}

impl Grid {
    pub fn patch(&self, uids: &[String], found: Vec<ItemSummary>) -> Option<Vec<Edit>> {
        let loaded: HashSet<&str> = self.rows.iter().map(|r| r.item.uid.as_str()).collect();
        if found.iter().any(|item| !loaded.contains(item.uid.as_str())) {
            return None;
        }
        let (mut edits, mut gone) = (Vec::new(), Vec::new());
        for (i, row) in self.rows.iter().enumerate().rev().filter(|(_, r)| uids.contains(&r.item.uid)) {
            match found.iter().find(|item| item.uid == row.item.uid) {
                Some(item) if *item != row.item => edits.insert(0, Edit::Set(i, Box::new(item.clone()))),
                Some(_) => {}
                None => gone.push((i, i + 1)),
            }
        }
        edits.extend(forward(gone));
        Some(edits)
    }
}

fn forward(mut gone: Vec<(usize, usize)>) -> Vec<Edit> {
    gone.sort_unstable();
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for (first, end) in gone {
        match runs.last_mut() {
            Some(run) if run.1 == first => run.1 = end,
            _ => runs.push((first, end)),
        }
    }
    let mut removed = 0;
    runs.into_iter()
        .map(|(first, end)| {
            let edit = Edit::Remove(first - removed, end - removed);
            removed += end - first;
            edit
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::summary;

    #[test]
    fn several_removals_go_front_to_back() {
        let mut grid = Grid { size: 256, ..Grid::default() };
        let all = ["Pond", "Kabe", "Orbits", "Dusk", "Cover", "Lights"];
        grid.apply(&Edit::Insert(0, all.iter().map(|uid| summary(uid)).collect()));
        let left = ["Kabe", "Dusk", "Lights"];
        let edits = grid.plan(left.iter().map(|uid| summary(uid)).collect());
        assert_eq!(edits, [Edit::Remove(0, 1), Edit::Remove(1, 2), Edit::Remove(2, 3)]);
        edits.iter().for_each(|edit| grid.apply(edit));
        let uids: Vec<_> = grid.rows.iter().map(|row| row.item.uid.as_str()).collect();
        assert_eq!(uids, left);
    }

    #[test]
    fn a_new_order_asks_for_every_row_while_something_is_chosen() {
        let named = |range: std::ops::Range<u32>| range.map(|i| summary(&format!("U{i:04}")));
        let mut grid = Grid { size: 256, total: 900, ..Grid::default() };
        grid.apply(&Edit::Insert(0, named(0..200).collect()));
        assert_eq!(grid.count(0, Some(true)), 200);
        grid.toggle(3, true);
        let asked = [Some(true), None, Some(false)].map(|fresh| grid.count(0, fresh));
        assert_eq!(asked, [900, 900, 200]);
        grid.reset(named(0..900).rev().collect(), true);
        assert_eq!(grid.selected().map(|i| i.uid.as_str()).collect::<Vec<_>>(), ["U0003"]);
    }

    #[test]
    fn a_patch_removes_front_to_back_in_runs() {
        let mut grid = Grid { size: 256, ..Grid::default() };
        let all = ["Pond", "Kabe", "Cover", "Lights", "Orbits", "Dusk"];
        grid.apply(&Edit::Insert(0, all.iter().map(|uid| summary(uid)).collect()));
        let gone: Vec<String> =
            ["Pond", "Kabe", "Cover", "Orbits"].iter().map(|uid| uid.to_string()).collect();
        let edits = grid.patch(&gone, Vec::new()).unwrap();
        assert_eq!(edits, [Edit::Remove(0, 3), Edit::Remove(1, 2)]);
        edits.iter().for_each(|edit| grid.apply(edit));
        let uids: Vec<_> = grid.rows.iter().map(|row| row.item.uid.as_str()).collect();
        assert_eq!(uids, ["Lights", "Dusk"]);
    }
}
