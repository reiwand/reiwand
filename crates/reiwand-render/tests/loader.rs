use reiwand_render::Renderer;
use std::sync::mpsc;
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(120);

#[test]
fn renderer_and_video_start_together_without_hanging() {
    let (done, finished) = mpsc::channel();
    let runner = done.clone();
    std::thread::spawn(move || {
        for _ in 0..40 {
            std::thread::scope(|s| {
                s.spawn(|| drop(Renderer::new()));
                s.spawn(|| drop(Renderer::new()));
                s.spawn(|| drop(reiwand_video::init()));
                s.spawn(|| {
                    reiwand_video::create_first_elements();
                });
            });
        }
        let _ = runner.send(());
    });
    drop(done);
    let start = Instant::now();
    finished
        .recv_timeout(DEADLINE)
        .unwrap_or_else(|_| panic!("renderer and video start-up hung for {:?}", start.elapsed()));
}
