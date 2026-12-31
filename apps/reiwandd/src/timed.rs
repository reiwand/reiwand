use std::cell::RefCell;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Steps {
    read: Duration,
    pictures: Duration,
    kept: u32,
    decoded: u32,
}

thread_local! {
    static ASKED: RefCell<Option<(Instant, Steps)>> = const { RefCell::new(None) };
}

pub struct Asking(bool);

impl Drop for Asking {
    fn drop(&mut self) {
        if self.0 {
            ASKED.with(|asked| asked.borrow_mut().take());
        }
    }
}

pub fn ask() -> Asking {
    ASKED.with(|asked| {
        let mut asked = asked.borrow_mut();
        let first = asked.is_none();
        asked.get_or_insert_with(|| (Instant::now(), Steps::default()));
        Asking(first)
    })
}

fn step(add: impl FnOnce(&mut Steps)) {
    ASKED.with(|asked| asked.borrow_mut().as_mut().map(|(_, steps)| add(steps)));
}

pub fn read<T>(work: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let done = work();
    step(|s| s.read += start.elapsed());
    done
}

pub fn scene(read: Duration, drawn: Duration, [kept, decoded]: [u32; 2]) {
    step(|s| s.read += read);
    pictures(drawn, kept, decoded);
}

pub fn reused() {
    step(|s| s.kept = if s.decoded == 0 { 1 } else { s.kept });
}

pub fn pictures(took: Duration, kept: u32, decoded: u32) {
    step(|s| (s.pictures, s.kept, s.decoded) = (s.pictures + took, s.kept + kept, s.decoded + decoded));
}

#[derive(Clone, Debug)]
pub struct Change {
    asked: Instant,
    sent: Instant,
    item: String,
    kind: &'static str,
    steps: Steps,
}

pub fn sent(kind: &'static str, item: impl FnOnce() -> Option<String>) -> Option<Box<Change>> {
    let (asked, steps) = ASKED.with(|asked| *asked.borrow())?;
    let item = item().unwrap_or_else(|| "-".to_owned());
    Some(Box::new(Change { asked, sent: Instant::now(), item, kind, steps }))
}

pub struct Pending {
    change: Change,
    taken: Instant,
    arrived: Option<Instant>,
}

impl Pending {
    pub fn taken(change: Change, now: Instant) -> Self {
        Self { change, taken: now, arrived: None }
    }

    pub fn arrive(&mut self, now: Instant) {
        self.arrived.get_or_insert(now);
    }

    pub fn arrived(&self) -> bool {
        self.arrived.is_some()
    }

    pub fn line(&self, output: &str, transition: Option<Instant>, presented: Instant) -> String {
        let Change { asked, sent, item, kind, steps } = &self.change;
        let arrived = self.arrived.unwrap_or(self.taken);
        let ms = |from: Instant, to: Instant| to.saturating_duration_since(from).as_millis();
        let started = transition.map(|at| at.max(arrived).min(presented));
        let transition = started.map_or("none".to_owned(), |at| ms(arrived, at).to_string());
        format!(
            "wallpaper changed: output={output} item={item} kind={kind} total_ms={} prepare_ms={} \
             read_ms={} pictures_ms={} kept={} decoded={} queue_ms={} build_ms={} transition_ms={transition} \
             frame_ms={}",
            ms(*asked, presented),
            ms(*asked, *sent),
            steps.read.as_millis(),
            steps.pictures.as_millis(),
            steps.kept,
            steps.decoded,
            ms(*sent, self.taken),
            ms(self.taken, arrived),
            ms(started.unwrap_or(arrived), presented),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    #[test]
    fn a_change_reports_its_steps_from_the_request_to_the_first_frame_and_they_add_up_to_the_total() {
        let start = Instant::now();
        let steps = Steps {
            read: Duration::from_millis(30),
            pictures: Duration::from_millis(90),
            kept: 7,
            decoded: 2,
        };
        let change = Change { asked: start, sent: at(start, 150), item: "abc".into(), kind: "scene", steps };
        let mut pending = Pending::taken(change, at(start, 155));
        assert!(!pending.arrived());
        pending.arrive(at(start, 255));
        pending.arrive(at(start, 900));
        assert!(pending.arrived());
        assert_eq!(
            pending.line("DP-1", Some(at(start, 260)), at(start, 275)),
            "wallpaper changed: output=DP-1 item=abc kind=scene total_ms=275 prepare_ms=150 read_ms=30 \
             pictures_ms=90 kept=7 decoded=2 queue_ms=5 build_ms=100 transition_ms=5 frame_ms=15"
        );
        assert!(pending.line("DP-1", None, at(start, 275)).ends_with("transition_ms=none frame_ms=20"));
    }

    #[test]
    fn steps_are_kept_only_while_a_change_is_asked_and_the_outer_request_starts_the_clock() {
        pictures(Duration::from_millis(5), 1, 1);
        reused();
        assert!(sent("picture", || None).is_none());
        let outer = ask();
        reused();
        reused();
        let first = sent("picture", || None).unwrap();
        assert_eq!((first.steps.kept, first.steps.decoded), (1, 0));
        {
            let _inner = ask();
            read(|| std::thread::sleep(Duration::from_millis(2)));
            pictures(Duration::from_millis(5), 3, 1);
        }
        let change = sent("scene", || Some("uid".into())).unwrap();
        assert_eq!((change.asked, change.item.as_str(), first.item.as_str()), (first.asked, "uid", "-"));
        assert_eq!((change.steps.kept, change.steps.decoded), (4, 1));
        assert!(change.steps.read >= Duration::from_millis(2));
        drop(outer);
        assert!(sent("scene", || None).is_none());
    }
}
