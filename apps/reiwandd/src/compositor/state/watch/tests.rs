use super::*;
use std::sync::mpsc;

const SHORT: Duration = Duration::from_millis(200);

type Heard = mpsc::Receiver<(Duration, &'static str, Vec<u64>)>;

fn watching(beat: &Beat, limits: Limits, stuck: Vec<u64>) -> Heard {
    let (told, heard) = mpsc::channel();
    let build = limits.build;
    let builds = move |older: Duration| if older == build * 2 { stuck.clone() } else { Vec::new() };
    watch(beat, limits, builds, move |held, step, builds| {
        let _ = told.send((held, step, builds));
    })
    .unwrap();
    heard
}

fn watched(beat: &Beat) -> mpsc::Receiver<(Duration, &'static str)> {
    let heard = watching(beat, Limits { all: SHORT, build: SHORT * 100 }, Vec::new());
    let (told, plain) = mpsc::channel();
    std::thread::spawn(move || {
        for (held, step, _) in heard {
            let _ = told.send((held, step));
        }
    });
    plain
}

#[test]
fn a_package_shader_build_holding_the_render_thread_is_reported_before_the_long_limit() {
    let beat = Beat::new();
    let heard = watching(&beat, Limits { all: SHORT * 100, build: SHORT }, vec![7]);
    beat.busy();
    beat.at(Step::Drawing);
    let (held, step, builds) =
        heard.recv_timeout(SHORT * 10).expect("the held render thread was not noticed");
    assert!(held >= SHORT && held < SHORT * 100, "{held:?}");
    assert_eq!((step, builds), ("drawing", vec![7]));
    let idle = Beat::new();
    let heard = watching(&idle, Limits { all: SHORT * 100, build: SHORT }, vec![7]);
    std::thread::sleep(SHORT * 3);
    assert!(
        heard.try_recv().is_err(),
        "a build in flight while the render thread waits for work is left to its wait"
    );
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
