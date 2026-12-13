use super::Shown;
use crate::Renderer;
use crate::scene::{Pixels, SceneView};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

fn decode(pixels: &Pixels) {
    drop(pixels.image());
    drop(pixels.levels());
}

impl Renderer {
    fn land(&self, view: &mut SceneView, s: &mut Shown, id: String) {
        let Some(pixels) = view.sources.get(&id).cloned() else { return };
        let (linear, mips) = s.looks.get(&id).copied().unwrap_or_default();
        let Some(mut image) = self.upload_pixels(&pixels, linear, mips) else {
            s.unread.insert(id);
            return;
        };
        if view.samplings.get(&id).is_some_and(|s| s.mipmaps == Some(true)) {
            image = self.mipped(&image, Some(&pixels));
        }
        pixels.release();
        view.covers.remove(&id);
        view.images.insert(id.clone(), image);
        s.last.insert(id, s.tick);
    }

    pub(super) fn landed(&self, view: &mut SceneView, s: &mut Shown) {
        if s.job.as_ref().is_some_and(|(_, done)| done.load(Ordering::Acquire)) {
            let (ids, _) = s.job.take().expect("checked above");
            ids.into_iter().for_each(|id| self.land(view, s, id));
        }
    }

    pub(super) fn bring(&self, view: &mut SceneView, s: &mut Shown, taken: Vec<String>) {
        if taken.is_empty() {
            return;
        }
        if !(s.aside && s.drawn) {
            return taken.into_iter().for_each(|id| self.land(view, s, id));
        }
        let list: Vec<Arc<Pixels>> = taken.iter().filter_map(|id| view.sources.get(id).cloned()).collect();
        let done = Arc::new(AtomicBool::new(false));
        let told = done.clone();
        let work = move || {
            list.iter().for_each(|p| decode(p));
            told.store(true, Ordering::Release);
            if Arc::strong_count(&told) == 1 {
                list.iter().for_each(|p| p.release());
            }
        };
        match std::thread::Builder::new().name("reiwand-pictures".into()).spawn(work) {
            Ok(_) => s.job = Some((taken, done)),
            Err(_) => taken.into_iter().for_each(|id| self.land(view, s, id)),
        }
    }
}
