use pipewire::spa::utils::result::AsyncSeq;

#[derive(Default)]
pub struct Settle {
    fresh: bool,
    asked: Option<AsyncSeq>,
    torn: bool,
}

impl Settle {
    pub fn allocated(&mut self) {
        *self = Self { fresh: true, ..Self::default() };
    }

    pub fn ask(&mut self, sync: impl FnOnce() -> Option<AsyncSeq>) {
        if std::mem::take(&mut self.fresh) {
            self.asked = sync();
        }
    }

    pub fn left(&mut self, others: bool) {
        let waiting = self.fresh || self.asked.is_some();
        self.torn = waiting || self.torn && others;
    }

    pub fn answered(&mut self, seq: AsyncSeq, linked: bool) -> Option<bool> {
        self.asked.take_if(|asked| *asked == seq)?;
        self.torn &= linked;
        Some(self.torn)
    }

    pub fn open(&self) -> bool {
        !self.fresh && self.asked.is_none() && !self.torn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(seq: i32) -> AsyncSeq {
        AsyncSeq::from_raw(1 << 30 | seq)
    }

    fn asked(settle: &mut Settle, seq: i32) {
        settle.ask(|| Some(answer(seq)));
    }

    #[test]
    fn frames_wait_until_the_server_has_the_memory_of_the_buffers() {
        let mut settle = Settle::default();
        assert!(settle.open());
        settle.allocated();
        assert!(!settle.open());
        asked(&mut settle, 7);
        assert!(!settle.open());
        assert_eq!(settle.answered(answer(6), true), None);
        assert_eq!(settle.answered(answer(7), true), Some(false));
        assert!(settle.open());
        settle.left(true);
        assert!(settle.open(), "a reader that leaves later changes nothing");
    }

    #[test]
    fn a_reader_that_leaves_before_the_answer_asks_for_new_buffers() {
        for early in [true, false] {
            let mut settle = Settle::default();
            settle.allocated();
            if early {
                settle.left(true);
            }
            asked(&mut settle, 3);
            if !early {
                settle.left(true);
            }
            assert_eq!(settle.answered(answer(3), true), Some(true));
            assert!(!settle.open(), "nothing goes out in the old buffers");
            settle.allocated();
            asked(&mut settle, 4);
            assert_eq!(settle.answered(answer(4), true), Some(false));
            assert!(settle.open());
        }
    }

    #[test]
    fn a_stream_without_readers_never_stays_closed() {
        let torn = || {
            let mut settle = Settle::default();
            settle.allocated();
            asked(&mut settle, 5);
            settle
        };
        let mut alone = torn();
        alone.left(false);
        assert_eq!(alone.answered(answer(5), false), Some(false));
        assert!(alone.open(), "the only reader left");
        let mut replaced = torn();
        replaced.left(false);
        assert_eq!(replaced.answered(answer(5), true), Some(true), "the next one came before the answer");
        let mut emptied = torn();
        emptied.left(true);
        assert_eq!(emptied.answered(answer(5), true), Some(true));
        emptied.left(true);
        assert!(!emptied.open(), "one still waits for its new buffers");
        emptied.left(false);
        assert!(emptied.open(), "the last one left before it got them");
    }
}
