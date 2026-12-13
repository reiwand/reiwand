use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, Once, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const BOUND: Duration = Duration::from_secs(1);
const TICK: Duration = Duration::from_millis(250);

static CUT: AtomicI32 = AtomicI32::new(-1);

type Builders = Vec<(JoinHandle<()>, Arc<AtomicBool>)>;

static BUILDERS: Mutex<Builders> = Mutex::new(Vec::new());

fn lock() -> MutexGuard<'static, Builders> {
    BUILDERS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn keep(thread: JoinHandle<()>, stop: Arc<AtomicBool>) {
    let mut builders = lock();
    builders.retain(|(t, _)| !t.is_finished());
    builders.push((thread, stop));
}

pub fn stop_builds() -> bool {
    let builders = std::mem::take(&mut *lock());
    builders.iter().for_each(|(_, stop)| stop.store(true, Relaxed));
    let until = Instant::now() + BOUND;
    while builders.iter().any(|(t, _)| !t.is_finished()) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(5));
    }
    let done = builders.iter().all(|(t, _)| t.is_finished());
    builders.into_iter().filter(|(t, _)| t.is_finished()).for_each(|(t, _)| drop(t.join()));
    done
}

pub fn finish_builds(code: i32) {
    if stop_builds() {
        return;
    }
    tracing::warn!("a package shader is still building; exiting without waiting for the driver");
    leave(code)
}

pub fn finish_gpu(code: i32) {
    if stop_builds() {
        if crate::Renderer::kept() {
            leave(code)
        }
        return;
    }
    finish_builds(code)
}

fn leave(code: i32) {
    drop(std::io::stdout().flush());
    drop(std::io::stderr().flush());
    reiwand_scene::end_trials();
    unsafe { libc::_exit(code) }
}

#[must_use]
pub struct Watch;

impl Drop for Watch {
    fn drop(&mut self) {
        CUT.store(-1, Relaxed);
    }
}

pub fn cut_stuck_builds(code: i32) -> Watch {
    CUT.store(code.max(0), Relaxed);
    static STARTED: Once = Once::new();
    STARTED.call_once(|| drop(std::thread::Builder::new().name("reiwand-watch".into()).spawn(watch)));
    Watch
}

fn watch() {
    loop {
        std::thread::sleep(TICK);
        let code = CUT.load(Relaxed);
        let stuck = super::flight::stuck(Instant::now(), super::packages::build_timeout());
        if code >= 0 && !stuck.is_empty() {
            cut(stuck, code);
        }
    }
}

fn cut(keys: Vec<u64>, code: i32) {
    let seconds = super::packages::build_timeout().saturating_mul(2).as_secs_f32();
    let said = format!(
        "Error: the render stopped: a package shader was still building after {seconds} s and drawing had stopped; its effect counts once as too slow to build (an effect counted twice is left out)\n"
    );
    unsafe { libc::write(2, said.as_ptr().cast(), said.len()) };
    let (tx, rx) = std::sync::mpsc::channel();
    drop(std::thread::Builder::new().spawn(move || {
        drop(reiwand_scene::strike_trying(&keys));
        reiwand_scene::end_trials();
        let _ = tx.send(());
    }));
    let _ = rx.recv_timeout(BOUND);
    unsafe { libc::_exit(code) }
}
