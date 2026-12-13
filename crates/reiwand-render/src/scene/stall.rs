use std::sync::{Mutex, OnceLock};
use std::time::Duration;

static GATE: Mutex<()> = Mutex::new(());

fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let asked = std::env::var("REIWAND_TEST_STALL_BUILDS").ok();
        let limit = asked.as_deref().and_then(|ms| ms.parse().ok()).map(Duration::from_millis);
        limit.inspect(|limit| super::packages::set_build_timeout(*limit));
        asked.is_some()
    })
}

pub(crate) fn building() {
    if on() {
        let _held = GATE.lock();
        loop {
            std::thread::park();
        }
    }
}

pub(crate) fn driver() {
    if on() {
        drop(GATE.lock());
    }
}
