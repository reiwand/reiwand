use super::Host;
use crate::{Error, Frame};
use reiwand_scene::ScriptOutputs;
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_micros(250);

impl Host {
    pub fn answer(&mut self, frame: &Frame, within: Duration) -> Result<Option<ScriptOutputs>, Error> {
        let (ends, sent, mut last) = (Instant::now() + within, self.sent, None);
        loop {
            let (flying, frames) = (self.sent > sent, self.frames);
            let out = self.exchange((!flying).then_some(frame))?;
            if flying && self.frames > frames {
                return Ok(Some(out.unwrap_or_else(|| self.unchanged())));
            }
            last = out.or(last);
            if Instant::now() >= ends {
                return Ok(last);
            }
            std::thread::sleep(POLL);
        }
    }
}
