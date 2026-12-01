use crate::{Error, Frame, Host, Setup};
use reiwand_scene::ScriptOutputs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub const HOST_ARG: &str = "--script-host";
const ANSWER: Duration = Duration::from_secs(5);
const POLL: Duration = Duration::from_millis(1);

pub fn serve_if_asked() {
    if std::env::args_os().nth(1).as_deref() != Some(std::ffi::OsStr::new(HOST_ARG)) {
        return;
    }
    let code = match crate::serve() {
        Ok(()) => 0,
        Err(_) => 1,
    };
    std::process::exit(code);
}

pub struct Remote {
    host: Host,
}

impl Remote {
    pub fn start(setup: &Setup, program: Option<(PathBuf, Vec<String>)>) -> Remote {
        let (program, args) = program.unwrap_or_else(|| ("/proc/self/exe".into(), vec![HOST_ARG.into()]));
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        Remote { host: Host::new(program, &args, setup) }
    }

    pub fn step(&mut self, frame: &Frame) -> Result<ScriptOutputs, Error> {
        let (ends, before) = (Instant::now() + ANSWER, self.host.frames());
        loop {
            match self.host.update(frame) {
                Ok(Some(out)) => return Ok(out),
                Ok(None) if self.host.frames() > before => return Ok(self.host.unchanged()),
                Ok(None) => {}
                Err(Error::Host(_)) if Instant::now() < ends => {}
                Err(e) => return Err(e),
            }
            if Instant::now() >= ends {
                return Err(Error::Host("the script host did not answer".into()));
            }
            std::thread::sleep(POLL);
        }
    }

    pub fn step_same(&mut self, frame: &Frame) -> Result<ScriptOutputs, Error> {
        let ends = Instant::now() + ANSWER;
        loop {
            match self.host.answer(frame, ends.saturating_duration_since(Instant::now())) {
                Ok(Some(out)) => return Ok(out),
                Err(Error::Host(_)) if Instant::now() < ends => std::thread::sleep(POLL),
                Ok(None) => return Err(Error::Host("the script host did not answer".into())),
                Err(e) => return Err(e),
            }
        }
    }
}
