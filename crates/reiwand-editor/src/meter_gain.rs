use reiwand_scene::{AudioFrame, Usual, UsualKey};
use std::sync::Mutex;
use std::time::Instant;

static USUAL: Mutex<Option<(UsualKey, Usual, Instant)>> = Mutex::new(None);

pub(crate) fn reset() {
    *USUAL.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

pub(crate) fn usual(frame: &AudioFrame, key: UsualKey) -> Usual {
    let mut guard = USUAL.lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    let (_, mut usual, at) = guard.take().filter(|(k, ..)| *k == key).unwrap_or((key, Usual::at(frame), now));
    usual.advance(frame, (now - at).as_secs_f32().min(1.0), key);
    *guard = Some((key, usual, now));
    usual
}
