use super::super::output::{Output, Shown, Tone};
use super::super::pictures::{self, Developed, Made};
use super::super::scene::SceneState;
use super::super::{Content, Picture, Settings, Spec};
use super::State;
use super::arrive::Arrival;
use image::RgbaImage;
use reiwand_core::Fit;
use std::sync::Arc;
use std::time::Instant;

impl State {
    pub(super) fn configure(&mut self, name: String, size: (u32, u32), mut spec: Spec) {
        let slot = spec.content.video().and_then(|reel| self.players.get_mut(reel));
        slot.into_iter().for_each(|slot| slot.revive(Instant::now()));
        self.outputs.get_mut(&name).into_iter().for_each(|o| o.refresh = spec.refresh);
        let resume = self.outputs.get(&name).and_then(|o| match (&o.shown.content, &spec.content) {
            (Content::Scene(old), Content::Scene(new))
                if old.pack.path == new.pack.path && new.hold.is_none() =>
            {
                o.shown.scene.as_ref().map(SceneState::time)
            }
            _ => None,
        });
        let clock = super::super::scene::clock::clock_for(&self.outputs, &name, &spec.content);
        let waited = self.waiting.remove(&name);
        let timed = spec.timed.take().map(|change| crate::timed::Pending::taken(*change, Instant::now()));
        let mut current = self.outputs.get_mut(&name).filter(|o| o.size == size);
        if let Some(o) = current.as_deref_mut().filter(|o| o.shown.matches(&spec)) {
            return toned(o, spec.tone);
        }
        if let Some(o) = current.as_deref_mut()
            && let (Content::Scene(old), Content::Scene(new)) = (&o.shown.content, &spec.content)
            && Arc::ptr_eq(&old.pack, &new.pack)
            && (o.shown.fit, o.shown.background) == (spec.fit, spec.background)
            && let Some(scene) = o.shown.scene.as_mut()
        {
            o.dirty |= scene.update(new.clone());
            scene.share(clock);
            scene.link(&mut self.scripts, &name);
            super::super::feed::declare(&name, Some(scene));
            o.shown.content = spec.content;
            return toned(o, spec.tone);
        }
        if let Some(o) = current.as_deref_mut()
            && let (Some(old), Some(new)) = (o.shown.content.page(), spec.content.page())
            && old.pack.path == new.pack.path
            && old.privacy == new.privacy
        {
            super::super::feed::declare_page(&name, new);
            o.shown.content = spec.content;
            return toned(o, spec.tone);
        }
        if let Some(waiting) = waited.and_then(|waiting| waiting.again(size, &spec)) {
            self.timed.extend(timed.map(|timed| (name.clone(), timed)));
            self.waiting.insert(name, waiting);
            return;
        }
        self.timed.remove(&name);
        self.timed.extend(timed.map(|timed| (name.clone(), timed)));
        let same = |o: &&mut Output| o.shown.fit == spec.fit && o.shown.content.same_look(&spec.content);
        let kept = current
            .filter(same)
            .and_then(|o| Some((o.shown.image.take()?, o.shown.uv?, o.shown.relief.take())));
        let (image, uv, relief) = match &mut spec.content {
            Content::Image(picture) => {
                let pixels = picture.pixels.take();
                kept.or_else(|| self.upload(&name, picture, pixels, spec.fit, size))
            }
            _ => kept,
        }
        .map_or((None, None, None), |(image, uv, relief)| (Some(image), Some(uv), relief));
        let kind = spec.kind;
        let (content, fit, background, transition, refresh, tone) =
            (spec.content, spec.fit, spec.background, spec.transition, spec.refresh, spec.tone);
        let scene = match &content {
            Content::Scene(s) => {
                let mut scene = SceneState::new(s.clone(), self.power);
                scene.remember(self.levels.kept(&scene), self.power);
                scene.calm(self.motion.calm);
                scene.guard(self.settings.flash_guard);
                resume.into_iter().for_each(|time| scene.resume(time));
                scene.share(clock);
                Some(scene)
            }
            _ => None,
        };
        let shown = Shown { content, fit, background, image, uv, transition, relief, scene, tone };
        self.receive(name, Arrival { shown, size, kind, refresh });
    }

    fn upload(
        &mut self,
        output: &str,
        picture: &Picture,
        pixels: Option<Arc<RgbaImage>>,
        fit: Fit,
        size: (u32, u32),
    ) -> Option<Made> {
        let decoded = pixels.as_deref().map(RgbaImage::dimensions);
        if let Some(shared) = self.pictures.shared(self.renderer, picture, decoded, (fit, size)) {
            return Some(shared);
        }
        let made = pictures::develop(self.renderer, output, picture, pixels, (fit, size))?;
        let developed =
            Developed { look: pictures::look(picture), image: made.0.clone(), relief: made.2.clone() };
        self.pictures.keep(developed, &mut self.outputs);
        Some(made)
    }

    pub(super) fn apply_settings(&mut self, settings: Settings) {
        let old = std::mem::replace(&mut self.settings, settings);
        self.power.max_fps = settings.max_fps;
        if std::mem::replace(&mut self.power.choice, settings.quality) != settings.quality {
            self.outputs.values_mut().filter(|o| o.shown.scene.is_some()).for_each(|o| o.dirty = true);
        }
        self.outputs.values_mut().for_each(|o| o.guard(settings.flash_guard));
        if old.software_parallax != settings.software_parallax && self.motion.software {
            self.restill();
        }
        self.hush();
        let mut players = self.players.values().filter(|s| s.volume > 0).filter_map(|s| s.player.as_ref());
        if !settings.muted && settings.volume > 0.0 && players.any(|p| !p.audio_enabled()) {
            self.players.retain(|_, slot| slot.volume == 0);
        }
    }

    pub(in crate::compositor) fn hush(&self) {
        let heard = (self.settings, self.locked);
        self.players.values().for_each(|slot| slot.hush(heard));
    }
}

fn toned(output: &mut Output, tone: Tone) {
    if output.shown.tone != tone {
        (output.shown.tone, output.dirty, output.stale, output.composed) = (tone, true, true, None);
    }
}
