use std::process::{Child, ChildStdin};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

const GRACE: Duration = Duration::from_millis(50);

pub(crate) struct Running {
    child: Option<Child>,
    pub(crate) input: Option<ChildStdin>,
    pub(crate) handover: Receiver<ChildStdin>,
    pub(crate) replies: Receiver<(u8, Vec<u8>)>,
    pub(crate) since: Instant,
    pub(crate) loaded: bool,
    pub(crate) idle: bool,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.input.take();
        let Some(mut child) = self.child.take() else { return };
        std::thread::spawn(move || {
            let end = Instant::now() + GRACE;
            while child.try_wait().is_ok_and(|done| done.is_none()) && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(5));
            }
            let _ = child.kill();
            let _ = child.wait();
        });
    }
}

impl Running {
    pub(crate) fn new(
        child: Child,
        handover: Receiver<ChildStdin>,
        replies: Receiver<(u8, Vec<u8>)>,
    ) -> Running {
        Running {
            child: Some(child),
            input: None,
            handover,
            replies,
            since: Instant::now(),
            loaded: false,
            idle: false,
        }
    }
}
