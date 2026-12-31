use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Default)]
pub(crate) struct Asks {
    latest: Mutex<(u64, HashMap<String, u64>)>,
    settling: Mutex<()>,
}

#[derive(Default)]
pub(crate) struct Turns {
    pub(crate) asked: Asks,
    pub(crate) drawn: Asks,
}

pub(crate) struct Ask<'a> {
    asks: &'a Asks,
    output: String,
    serial: u64,
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Asks {
    pub(crate) fn ask(&self, output: &str) -> Ask<'_> {
        let mut latest = held(&self.latest);
        latest.0 += 1;
        let serial = latest.0;
        latest.1.insert(output.to_owned(), serial);
        Ask { asks: self, output: output.to_owned(), serial }
    }
}

impl Ask<'_> {
    pub(crate) fn passed(&self) -> bool {
        let latest = held(&self.asks.latest);
        let newer = |name: &str| latest.1.get(name).is_some_and(|serial| *serial > self.serial);
        newer(&self.output) || newer("")
    }

    pub(crate) fn settle<T>(&self, act: impl FnOnce() -> T) -> Option<T> {
        let _settling = held(&self.asks.settling);
        (!self.passed()).then(act)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_ask_for_the_same_output_or_for_all_passes_the_older_one() {
        let asks = Asks::default();
        let (first, other) = (asks.ask("DP-1"), asks.ask("DP-2"));
        assert!(!first.passed() && !other.passed());
        let second = asks.ask("DP-1");
        assert!(first.passed() && !other.passed() && !second.passed());
        let all = asks.ask("");
        assert!(second.passed() && other.passed() && !all.passed());
        let after = asks.ask("DP-2");
        assert!(!all.passed() && !after.passed());
    }

    #[test]
    fn only_the_latest_ask_settles() {
        let asks = Asks::default();
        let first = asks.ask("DP-1");
        let second = asks.ask("DP-1");
        assert_eq!(first.settle(|| 1), None);
        assert_eq!(second.settle(|| 2), Some(2));
    }
}
