use super::FLIGHT;
use std::time::{Duration, Instant};

pub(crate) fn stuck(now: Instant, limit: Duration) -> Vec<u64> {
    let Ok(f) = FLIGHT.try_lock() else { return Vec::new() };
    overdue(&f.building, f.moved, now, limit)
}

pub fn stuck_builds(older: Duration) -> Vec<u64> {
    let Ok(f) = FLIGHT.try_lock() else { return Vec::new() };
    let now = Instant::now();
    f.building
        .iter()
        .filter(|(_, since)| now.saturating_duration_since(*since) > older)
        .map(|(k, _)| *k)
        .collect()
}

fn overdue(building: &[(u64, Instant)], moved: Option<Instant>, now: Instant, limit: Duration) -> Vec<u64> {
    let late = |since: Instant, by: Duration| now.saturating_duration_since(since) > by;
    if moved.is_some_and(|moved| !late(moved, limit)) {
        return Vec::new();
    }
    building.iter().filter(|(_, since)| late(*since, limit.saturating_mul(2))).map(|(k, _)| *k).collect()
}

#[cfg(test)]
mod tests {
    use super::overdue;
    use std::time::{Duration, Instant};

    const LIMIT: Duration = Duration::from_secs(10);

    #[test]
    fn a_build_past_twice_the_limit_with_the_drawing_thread_still_is_cut() {
        let start = Instant::now();
        let at = |s: u64| start + Duration::from_secs(s);
        let building = [(1, at(0)), (2, at(15))];
        assert_eq!(overdue(&building, Some(at(1)), at(21), LIMIT), vec![1]);
        assert_eq!(overdue(&building, None, at(21), LIMIT), vec![1]);
        assert!(overdue(&building, Some(at(12)), at(21), LIMIT).is_empty(), "the drawing thread moved");
        assert!(overdue(&building, Some(at(1)), at(19), LIMIT).is_empty(), "not past twice the limit");
        assert!(overdue(&[], None, at(60), LIMIT).is_empty());
    }
}
