use crate::daemon::Daemon;
pub(crate) use reiwand_lights::*;

pub(crate) fn follow(daemon: &Daemon) {
    let wanted = daemon.state().config.rgb.clone();
    reiwand_lights::follow(wanted, || Host {
        wake: Box::new(daemon.compositor.waker()),
        disk: daemon.store.data.join("rgb-modes.json"),
        allowed: crate::inputs::lights,
    });
}
