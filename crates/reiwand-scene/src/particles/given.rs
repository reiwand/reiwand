#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BirthAsked<'a> {
    pub system: &'a str,
    pub emitter: usize,
    pub count: u64,
    pub parent: Option<u32>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BirthGiven {
    pub place: Option<[f32; 3]>,
    pub speed: Option<[f32; 3]>,
    pub size: Option<f32>,
    pub turn: Option<f32>,
    pub turn_speed: Option<f32>,
    pub tilt: Option<[f32; 4]>,
    pub life: Option<f32>,
    pub colour_draw: Option<f32>,
    pub frame_draw: Option<f32>,
}

pub trait BirthInputs {
    fn birth(&mut self, asked: &BirthAsked<'_>) -> BirthGiven;
}

pub(super) struct Asker<'a> {
    pub(super) system: &'a str,
    pub(super) inputs: &'a mut dyn BirthInputs,
}

pub(super) const BELOW_ONE: f32 = 0.999_999_94;

pub(super) fn draw(given: Option<f32>, own: impl FnOnce() -> f32) -> f32 {
    given.map_or_else(own, |v| v.clamp(0.0, BELOW_ONE))
}

impl super::Cloud {
    pub(super) fn given(
        &mut self,
        e: usize,
        parent: Option<u32>,
        asker: &mut Option<Asker<'_>>,
    ) -> BirthGiven {
        let count = self.born[e.min(super::MAX_EMITTERS - 1)];
        self.born[e.min(super::MAX_EMITTERS - 1)] += 1;
        asker.as_mut().map_or_else(BirthGiven::default, |a| {
            a.inputs.birth(&BirthAsked { system: a.system, emitter: e, count, parent })
        })
    }

    pub(super) fn unplaced(&mut self, e: usize, parent: Option<u32>, n: u32, asker: &mut Option<Asker<'_>>) {
        match asker {
            Some(_) => (0..n).for_each(|_| _ = self.given(e, parent, asker)),
            None => self.born[e.min(super::MAX_EMITTERS - 1)] += u64::from(n),
        }
    }
}
