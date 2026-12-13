use super::Runtime;
use crate::BANDS;
use crate::input::{AudioFrame, Usual, usual_key};

impl Runtime {
    pub fn heard(&self) -> &[[f32; BANDS]] {
        &self.slots
    }

    pub fn heard_reduced(&self) -> &[(u8, Vec<f32>)] {
        &self.reduced
    }

    pub fn give_reduced(&mut self, listen: usize, row: &[f32]) {
        if listen < self.scene.listens.len() {
            self.reduced.push((listen as u8, row.to_vec()));
        }
    }

    pub fn rehear(&mut self) {
        let audio = self.audio.clone();
        self.listen_slots(&audio);
    }

    pub fn give_heard(&mut self, listen: usize, row: [f32; BANDS]) {
        if self.slots.len() != self.scene.listens.len() {
            let audio = self.audio.clone();
            self.listen_slots(&audio);
        }
        if let Some(slot) = self.slots.get_mut(listen) {
            *slot = row;
        }
    }

    pub(super) fn listen_slots(&mut self, audio: &AudioFrame) {
        self.slots.clear();
        self.reduced.clear();
        let usual = self.usual.get_mut();
        for l in &self.scene.listens {
            let usual = l
                .surging()
                .then(|| &*usual.entry(usual_key(&l.binding())).or_insert_with(|| Usual::at(audio)));
            self.slots.push(l.bands(audio, usual));
        }
    }
}
