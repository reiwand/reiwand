use crate::grid::Grid;
use std::collections::HashMap;

#[derive(Default)]
pub struct Asking {
    pub busy: bool,
    pub pending: Option<(usize, usize)>,
    pub failures: u8,
}

pub struct Answered {
    pub changed: Vec<usize>,
    pub again: Option<(usize, usize)>,
    pub retry: Option<std::time::Duration>,
}

impl Grid {
    pub fn request(&mut self, first: usize, last: usize) -> Option<Vec<String>> {
        if self.asking.busy {
            self.asking.pending = Some((first, last));
            return None;
        }
        let wanted = self.ask(first, last)?;
        self.asking.busy = true;
        Some(wanted)
    }

    pub fn answered(&mut self, found: Option<HashMap<String, String>>) -> Answered {
        self.asking.busy = false;
        let again = self.asking.pending.take();
        let Some(found) = found else {
            self.sent.clear();
            self.asking.failures = self.asking.failures.saturating_add(1);
            let wait = 1u64 << self.asking.failures.saturating_sub(1).min(5);
            let retry = again.is_none().then(|| std::time::Duration::from_secs(wait.min(30)));
            return Answered { changed: Vec::new(), again, retry };
        };
        self.asking.failures = 0;
        let changed = found.iter().flat_map(|(uid, path)| self.thumb(uid, path)).collect();
        Answered { changed, again, retry: None }
    }
}
