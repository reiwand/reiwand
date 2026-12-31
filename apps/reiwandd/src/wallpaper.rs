use crate::apply::Media;
use crate::compositor::{Content, Movie, SceneSpec, Spec, lock};
use crate::daemon::Daemon;
use anyhow::Context;
use image::RgbaImage;
use reiwand_core::{Edit, Fit, Place};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};
use zbus::fdo::Error::InvalidArgs;

mod pictures;

pub(crate) type Upload = ((u32, u32), Fit, PathBuf, Option<SystemTime>, Option<Arc<Edit>>, Place);

static ORDER: Mutex<()> = Mutex::new(());

pub(crate) fn modified(path: &Path) -> anyhow::Result<Option<SystemTime>> {
    let metadata = std::fs::metadata(path).with_context(|| format!("cannot read {}", path.display()))?;
    Ok(metadata.modified().ok())
}

impl Daemon {
    pub fn configure_output(&self, output: &str) -> Option<Arc<RgbaImage>> {
        let turn = self.turns.drawn.ask(output);
        let _order = lock(&ORDER);
        if turn.passed() {
            return None;
        }
        let pixels = self.configured(output, &turn);
        self.changes.changed("state", vec![output.to_owned()]);
        pixels
    }

    fn configured(&self, output: &str, turn: &crate::asks::Ask<'_>) -> Option<Arc<RgbaImage>> {
        let (size, mut resolved, chosen, uploaded, refresh, filter) = {
            let st = self.state();
            let info = st.outputs.get(output)?;
            let (resolved, chosen) = (st.config.resolve(output), st.config.chosen(output));
            (info.size, resolved, chosen, info.uploaded.clone(), st.refresh(output), st.config.filter(output))
        };
        if self.surface_rests(output) || self.show_pattern(output, size, refresh) {
            return None;
        }
        let (image, mut transition) = self.media_of(output, resolved.playlist.take(), resolved.image.take());
        let display = image.as_deref().map(crate::look::display).unwrap_or_default();
        let shown = image.as_deref().map(|path| self.shown_look((output, path), chosen, &display));
        (resolved.fit, resolved.background) = shown.unwrap_or((resolved.fit, resolved.background));
        let draft = self.state().drafts.get(output).map(|d| (d.pack.clone(), d.hold, d.values.clone()));
        transition = draft.as_ref().map_or(transition, |_| Some(Duration::ZERO));
        let tried = draft.as_ref().and_then(|d| d.2.clone());
        let (hold, page_quality) =
            (draft.as_ref().and_then(|d| d.1), draft.as_ref().and_then(|d| d.0.quality()));
        let media = match &draft {
            Some((d, _, _)) => Some(Ok(d.media())),
            None => image.clone().map(|image| self.media_while(image, &|| !turn.passed())),
        };
        if turn.passed() && matches!(media, Some(Err(_))) {
            return None;
        }
        let quiet = crate::hearing::silent(output, self.state().drafts.get(output).map(|d| d.listen));
        let heard = if quiet { 0.0 } else { self.heard(output, image.as_deref()) };
        let (mut shown_scene, mut shown_video, mut turn, mut fit) = (None, None, None, resolved.fit);
        let mut failed = None;
        let (content, upload) = match media {
            None => (Content::Color, None),
            Some(Err(e)) => (unshown(output, &e, &mut failed), None),
            Some(Ok(Media::Video(path, props))) => {
                let movie = match &props {
                    Some(p) => p.movie(path, &p.values(&self.state().scene_values(output, &p.id))),
                    None => Movie::plain(path),
                };
                shown_video = props;
                (Content::Video(movie.heard(heard)), None)
            }
            Some(Ok(Media::Scene(pack))) => {
                let (values, stale) = {
                    let st = self.state();
                    let stored = crate::drafts::layers(&st, tried.as_ref(), output, &pack.props.id);
                    (pack.props.values(&stored), pack.props.stale(&stored))
                };
                stale.iter().for_each(|w| tracing::warn!(output, scene = pack.props.id, "{w}"));
                let (extra, clips) = self.scene_extra(&pack, &values);
                turn = crate::picks::next_turn(&pack.props.properties, &values);
                shown_scene = Some(pack.clone());
                let moving = self.store.read(|lib| lib.moves(&pack.props.id)).unwrap_or(false);
                let quality = crate::drafts::scene_quality(&self.state().config, output);
                fit = self.scene_fit(output, chosen.0, &display, pack.scene.canvas.fit);
                (
                    Content::Scene(SceneSpec {
                        span: self.scene_span(output, fit, pack.scene.canvas.size),
                        pack,
                        values,
                        extra,
                        clips,
                        hold,
                        moving,
                        quality,
                        fit,
                        drafted: draft.is_some(),
                        heard,
                    }),
                    None,
                )
            }
            Some(Ok(Media::Web(pack))) => (
                Content::Web(self.page_on(output, pack, &mut shown_video, (page_quality, tried), heard)),
                None,
            ),
            Some(Ok(Media::Picture(file))) => {
                match self.picture(output, file, (size, resolved.fit), uploaded) {
                    Ok((picture, upload)) => {
                        fit = upload.1;
                        (Content::Image(picture), Some(upload))
                    }
                    Err(e) => (unshown(output, &e, &mut failed), None),
                }
            }
        };
        let accent = self.accent(output, (image.as_deref(), &display), &content, shown_video.as_deref());
        let pixels = content.pixels();
        let tones = self.tones(output, image.as_deref(), pixels.as_deref());
        let tone = crate::look::tone(&display, &content, (filter, self.state().config.hdr(output)));
        let kind = self.state().config.transition(output);
        let timed = crate::timed::sent(named(&content), || self.shown_item(output));
        let background = resolved.background;
        let spec = Spec { content, fit, background, transition, kind, refresh, tone, timed };
        self.compositor.configure(output, size, spec);
        let mut st = self.state();
        if let Some(info) = st.outputs.get_mut(output) {
            (info.uploaded, info.scene, info.video, info.accent) = (upload, shown_scene, shown_video, accent);
            (info.unshown, info.placed) = (failed, info.scene.as_ref().map(|_| fit));
            (info.tones, info.shown) = (tones, image);
            info.spread = fit == Fit::Span && !crate::drafts::virtual_output(output);
        }
        st.turns.remove(output);
        st.missed.remove(output);
        st.turns.extend(turn.map(|at| (output.to_owned(), at)));
        drop(st);
        self.turned.notify_one();
        self.apply_activity();
        pixels
    }

    pub fn configure_all(&self) {
        let outputs: Vec<String> = self.state().outputs.keys().cloned().collect();
        let spread = self.spreading();
        let _decoded: Vec<_> = outputs.iter().filter_map(|o| self.configure_output(o)).collect();
        if self.spreading() != spread {
            let _decoded: Vec<_> = outputs.iter().filter_map(|o| self.configure_output(o)).collect();
        }
    }

    pub fn set_wallpaper(&self, path: &Path, output: &str, fit: Option<Fit>) -> anyhow::Result<()> {
        let path = std::fs::canonicalize(path).with_context(|| crate::flatpak::not_found(path))?;
        if reiwand_library::Kind::detect(&path) == Some(reiwand_library::Kind::Package) {
            return Err(InvalidArgs("import the package and use Library1.Apply".into()).into());
        }
        let (_asking, ask) = (crate::timed::ask(), self.turns.asked.ask(output));
        let _decoded = match self.check_media_while(&path, &|| !ask.passed()) {
            Err(_) if ask.passed() => return Ok(()),
            checked => checked?,
        };
        let shown = || {
            self.state().decks.again(&path);
            self.change_output(output, |c| {
                c.set_image(output, path.clone(), fit);
                Ok(())
            })
        };
        ask.settle(shown).unwrap_or(Ok(()))
    }
}

fn named(content: &Content) -> &'static str {
    match content {
        Content::Color => "color",
        Content::Image(_) => "picture",
        Content::Video(_) => "video",
        Content::Scene(_) => "scene",
        Content::Web(_) => "web",
    }
}

fn unshown(output: &str, error: &anyhow::Error, failed: &mut Option<String>) -> Content {
    tracing::warn!(output, "cannot show the wallpaper ({}); showing the color instead", error.root_cause());
    tracing::debug!("{error:#}");
    *failed = Some(crate::words::unshown(&error.root_cause().to_string()));
    Content::Color
}
