use super::*;
use crate::Soundtrack;
use crate::bank::Bank;
use std::sync::mpsc;
use std::time::Instant;

fn stuck_for(hold: Duration) -> mpsc::Receiver<()> {
    let (taken, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let turn = Turn::take(SETTLE).expect("a free turn");
        let _ = taken.send(());
        std::thread::sleep(hold);
        drop(turn);
    });
    rx.recv().expect("the stuck change started");
    rx
}

#[test]
fn a_stuck_audio_output_neither_blocks_the_caller_nor_the_changes_after_it() {
    if gst::init().is_err() {
        return;
    }
    let pipeline = gst::Pipeline::new().upcast::<gst::Element>();
    let _stuck = stuck_for(Duration::from_millis(600));
    let start = Instant::now();
    let sound = Soundtrack::open(&Bank::new(Vec::new()), &[], &[], 0.0, |_| {});
    assert!(start.elapsed() < Duration::from_millis(300), "opening a sound waited for another output");
    let waited = Instant::now();
    assert!(change_within(&pipeline, gst::State::Ready, Duration::from_millis(100)).is_err());
    assert!(waited.elapsed() < Duration::from_millis(400), "a change waited past its limit");
    std::thread::sleep(Duration::from_millis(600));
    assert!(change(&pipeline, gst::State::Ready, true).is_ok(), "the outputs stayed blocked");
    let _ = change(&pipeline, gst::State::Null, true);
    drop(sound);
}
