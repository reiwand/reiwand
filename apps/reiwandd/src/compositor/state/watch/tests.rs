use super::*;
use std::sync::mpsc;

const SHORT: Duration = Duration::from_millis(200);

fn watched(beat: &Beat) -> mpsc::Receiver<(Duration, &'static str)> {
    let (told, heard) = mpsc::channel();
    watch(beat, SHORT, move |held, step| {
        let _ = told.send((held, step));
    })
    .unwrap();
    heard
}

#[test]
fn a_render_thread_busy_past_the_limit_is_reported_with_its_step() {
    let beat = Beat::new();
    let heard = watched(&beat);
    beat.busy();
    beat.at(Step::Players);
    let (held, step) = heard.recv_timeout(SHORT * 10).expect("a stuck render thread was not noticed");
    assert!(held >= SHORT, "{held:?}");
    assert_eq!(step, "video players");
}

#[test]
fn a_render_thread_that_keeps_coming_back_or_waits_for_work_is_left_alone() {
    let beat = Beat::new();
    let heard = watched(&beat);
    for _ in 0..10 {
        beat.busy();
        beat.at(Step::Drawing);
        std::thread::sleep(SHORT / 4);
        beat.idle();
    }
    std::thread::sleep(SHORT * 3);
    assert!(heard.try_recv().is_err(), "an idle or working render thread was taken for stuck");
    drop(beat);
    assert!(heard.recv_timeout(SHORT * 2).is_err(), "the watch outlived the render thread");
}

#[test]
fn the_limit_leaves_room_for_the_longest_gpu_wait() {
    assert_eq!(limit(Duration::from_secs(10)), Duration::from_secs(60));
    assert_eq!(limit(Duration::from_secs(60)), Duration::from_secs(240));
}
