use super::{Flight, Herd};
use reiwand_scene::{BirthInputs, Cloud};
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Clone, Default)]
pub struct BirthsInput(pub Option<Arc<Mutex<dyn BirthInputs + Send>>>);

impl BirthsInput {
    pub fn new(inputs: impl BirthInputs + Send + 'static) -> BirthsInput {
        BirthsInput(Some(Arc::new(Mutex::new(inputs))))
    }

    pub(super) fn brood(
        &self,
        herd: &Herd,
        flight: &mut Flight,
        over: &[[u32; reiwand_scene::MAX_EMITTERS]],
    ) {
        let names: Vec<&str> = herd.names.iter().map(String::as_str).collect();
        let mut held = self.0.as_ref().map(|i| i.lock().unwrap_or_else(PoisonError::into_inner));
        let births = held.as_mut().map(|i| (names.as_slice(), &mut **i as &mut dyn BirthInputs));
        Cloud::brood_given(
            &mut flight.clouds,
            &flight.sims,
            &herd.bake.hosts,
            &herd.bake.points,
            over,
            births,
        );
    }
}

impl std::fmt::Debug for BirthsInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() { "BirthsInput(given)" } else { "BirthsInput(engine)" })
    }
}

impl PartialEq for BirthsInput {
    fn eq(&self, other: &BirthsInput) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        }
    }
}

impl crate::SceneView {
    pub fn set_birth_inputs(&mut self, births: BirthsInput) {
        self.swarms.iter_mut().for_each(|s| s.births = births.clone());
    }
}
