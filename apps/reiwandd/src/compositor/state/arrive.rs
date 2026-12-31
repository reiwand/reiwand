use super::super::output::{Output, Shown, Sink};
use super::super::scene::SceneState;
use super::super::surface::Screen;
use super::super::{Command, Content, SceneSpec, Spec, lock};
use super::State;
use reiwand_core::TransitionKind;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub(super) struct Arrival {
    pub(super) shown: Shown,
    pub(super) size: (u32, u32),
    pub(super) kind: TransitionKind,
    pub(super) refresh: u32,
}

pub(in crate::compositor) struct Waiting {
    arrival: Arrival,
    built: Arc<Mutex<Option<SceneState>>>,
    fresh: Option<SceneSpec>,
}

impl Waiting {
    pub(super) fn again(mut self, size: (u32, u32), spec: &Spec) -> Option<Waiting> {
        let shown = &mut self.arrival.shown;
        let same = self.arrival.size == size && shown.matches(spec) && shown.tone == spec.tone;
        let (Content::Scene(old), Content::Scene(new)) = (&shown.content, &spec.content) else { return None };
        if !same || !Arc::ptr_eq(&old.pack, &new.pack) {
            return None;
        }
        self.fresh = Some(new.clone());
        (shown.content, shown.transition) = (spec.content.clone(), spec.transition);
        (self.arrival.kind, self.arrival.refresh) = (spec.kind, spec.refresh);
        Some(self)
    }
}

impl State {
    pub(super) fn receive(&mut self, name: String, mut arrival: Arrival) {
        let shows = self.outputs.get(&name).is_some_and(|o| o.size == arrival.size);
        let Some(mut scene) = arrival.shown.scene.take_if(|_| shows) else {
            return self.arrive(name, arrival);
        };
        let built = Arc::new(Mutex::new(None));
        let (slot, tx, renderer) = (built.clone(), self.tx.clone(), self.renderer);
        let frame = ((arrival.size, arrival.refresh), self.power);
        let build = move || {
            scene.prepare(renderer, frame);
            *lock(&slot) = Some(scene);
            drop(tx.send(Command::Wake));
        };
        if let Err(e) = std::thread::Builder::new().name("reiwand-scene".into()).spawn(build) {
            crate::fatal(&format!("cannot start the thread that builds scenes: {e}"));
        }
        self.waiting.insert(name, Waiting { arrival, built, fresh: None });
    }

    pub(super) fn arrive_built(&mut self) {
        let built =
            |(name, waiting): (&String, &Waiting)| lock(&waiting.built).is_some().then(|| name.clone());
        let ready: Vec<String> = self.waiting.iter().filter_map(built).collect();
        for name in ready {
            let Some(Waiting { mut arrival, built, fresh }) = self.waiting.remove(&name) else { continue };
            let mut scene = lock(&built).take();
            if let (Some(scene), Some(spec)) = (scene.as_mut(), fresh) {
                scene.update(spec);
            }
            arrival.shown.scene = scene;
            self.arrive(name, arrival);
        }
    }

    pub(super) fn arrive(&mut self, name: String, arrival: Arrival) {
        let Arrival { mut shown, size, kind, refresh } = arrival;
        tracing::debug!(output = name, "content arrives");
        self.timed.get_mut(&name).into_iter().for_each(|timed| timed.arrive(std::time::Instant::now()));
        if let Some(scene) = shown.scene.as_mut() {
            scene.link(&mut self.scripts, &name);
        }
        match shown.content.page() {
            Some(page) => super::super::feed::declare_page(&name, page),
            None => super::super::feed::declare(&name, shown.scene.as_ref()),
        }
        let cut = kind == TransitionKind::None;
        let lasts = shown.transition.unwrap_or(self.settings.transition);
        let transition = !cut && lasts != Duration::ZERO;
        let reduced = self.settings.less_motion.reduces(self.motion.calm);
        match self.outputs.get_mut(&name) {
            Some(output) => {
                let (passing, told) = super::super::crossing::choose(&output.shown, &shown, kind, reduced);
                output.show(shown, size, transition, self.exporter.is_streaming(&name));
                output.begin(passing, told, transition, (self.renderer, &self.tx));
            }
            None => {
                let sink =
                    self.windows.remove(&name).map_or(Sink::Stream(None), |w| Sink::Surface(Screen::new(w)));
                let nothing = name.starts_with(reiwand_core::config::PRIVATE_PREFIX)
                    && matches!(shown.content, Content::Color);
                let mut output = Output::new(size, shown, sink, refresh);
                output.blank = nothing;
                self.outputs.insert(name.clone(), output);
            }
        }
        self.pictures.prune(&self.outputs);
        self.follow(&name);
    }
}
