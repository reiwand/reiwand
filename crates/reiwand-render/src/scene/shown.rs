use super::{SceneAssets, SceneView};
use crate::{RenderError, Renderer};
use reiwand_scene::{Content, Frame, PictureUses, Scene};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

mod fetch;

pub(crate) const FULL: &str =
    "its pictures do not fit in the picture memory of this device together with the others shown";
pub(crate) const UNREAD: &str = "its picture could not be read";

pub(crate) struct Shown {
    room: u64,
    uses: PictureUses,
    looks: HashMap<String, (bool, Option<bool>)>,
    last: HashMap<String, u64>,
    tick: u64,
    aside: bool,
    drawn: bool,
    job: Option<(Vec<String>, Arc<AtomicBool>)>,
    unread: HashSet<String>,
    wanted: Vec<String>,
    pub(super) left: Vec<(String, &'static str)>,
}

impl Shown {
    pub(super) fn new(scene: &Scene, assets: &SceneAssets) -> Option<Shown> {
        let room = assets.room?;
        let uses = scene.picture_uses(|id| assets.images.contains_key(id));
        let waits = |id: &&String| scene.assets.contains_key(*id) && !uses.always.contains(*id);
        let look = |id: &String| {
            (id.clone(), (super::sampling::linear(scene, id), super::sampling::mips(scene, id)))
        };
        let looks = assets.images.keys().filter(waits).map(look).collect();
        let (last, unread, wanted, left) = Default::default();
        Some(Shown {
            room,
            uses,
            looks,
            last,
            tick: 0,
            aside: false,
            drawn: false,
            job: None,
            unread,
            wanted,
            left,
        })
    }

    pub(super) fn waits(&self, id: &str) -> bool {
        self.looks.contains_key(id)
    }

    pub(super) fn forget(&mut self, id: &str) {
        self.last.remove(id);
        self.unread.remove(id);
    }
}

fn named(uses: &PictureUses, frame: &Frame<'_>, i: usize, each: &mut dyn FnMut(&str)) {
    let d = &frame.draws[i];
    uses.layers.get(&d.layer.id).into_iter().flatten().for_each(|id| each(id));
    match &d.content {
        Content::Image { asset, .. } => each(asset),
        Content::Mesh { texture: Some(texture), .. } => each(texture),
        _ => {}
    }
    d.mask_texture.iter().for_each(|id| each(id));
    for e in &frame.effects[d.effects.clone()] {
        e.mask_texture.iter().for_each(|id| each(id));
        e.textures.iter().for_each(|(_, id)| each(id));
    }
}

pub(super) fn release(shown: &Option<Shown>, assets: &SceneAssets) {
    let now = |id: &String| !shown.as_ref().is_some_and(|s| s.waits(id));
    assets.images.iter().filter(|(id, _)| now(id)).for_each(|(_, pixels)| pixels.release());
}

fn used(view: &SceneView) -> u64 {
    let mut seen = HashSet::new();
    let held = view.sources.iter().filter(|(id, p)| view.images.contains_key(*id) || p.stays());
    held.filter(|(_, p)| seen.insert(Arc::as_ptr(p))).map(|(_, p)| p.bytes()).fold(0, u64::saturating_add)
}

impl SceneView {
    pub fn decode_aside(&mut self, on: bool) {
        self.shown.iter_mut().for_each(|s| s.aside = on);
    }

    pub fn loading(&self) -> bool {
        self.shown.as_ref().is_some_and(|s| s.job.is_some())
    }

    fn settle(&mut self) {
        self.marks.clear();
        self.pool.glow.baked = None;
        let kept: HashSet<u64> = self.images.values().map(|i| i.0.id).collect();
        self.pool.exact.retain(|id, _| kept.contains(id));
        let pool = &mut self.pool;
        self.caches.drain().for_each(|(_, c)| pool.give(c.tex));
    }

    fn admit(&mut self, s: &mut Shown) -> Vec<String> {
        let (mut taken, mut held) = (Vec::new(), HashSet::new());
        let mut used = used(self);
        for id in std::mem::take(&mut s.wanted) {
            let Some(pixels) = self.sources.get(&id).cloned() else { continue };
            let shared =
                self.images.keys().any(|k| self.sources.get(k).is_some_and(|p| Arc::ptr_eq(p, &pixels)));
            let need = if shared || !held.insert(Arc::as_ptr(&pixels)) { 0 } else { pixels.bytes() };
            while used + need > s.room {
                let idle = s.last.iter().filter(|(_, at)| **at < s.tick).min_by_key(|(_, at)| **at);
                let Some(gone) = idle.map(|(id, _)| id.clone()) else { break };
                s.last.remove(&gone);
                self.images.remove(&gone);
                self.covers.remove(&gone);
                used = self::used(self) + taken.iter().map(|(_, n)| n).sum::<u64>();
            }
            if used + need <= s.room {
                used += need;
                taken.push((id, need));
            } else {
                held.remove(&Arc::as_ptr(&pixels));
            }
        }
        taken.into_iter().map(|(id, _)| id).collect()
    }
}

impl Renderer {
    pub(super) fn shown<'f>(
        &self,
        view: &mut SceneView,
        frame: &Frame<'f>,
        size: (u32, u32),
    ) -> Result<Option<Frame<'f>>, RenderError> {
        self.check_target(size.0, size.1)?;
        let Some(mut s) = view.shown.take() else {
            self.judge(view, frame);
            return Ok(None);
        };
        s.tick += 1;
        let before = view.images.len();
        self.landed(view, &mut s);
        let Shown { uses, last, wanted, looks, unread, tick, .. } = &mut s;
        for i in 0..frame.draws.len() {
            named(uses, frame, i, &mut |id| match view.images.contains_key(id) {
                true => drop(last.get_mut(id).map(|at| *at = *tick)),
                false
                    if looks.contains_key(id) && !unread.contains(id) && !wanted.iter().any(|w| w == id) =>
                {
                    wanted.push(id.to_owned())
                }
                false => {}
            });
        }
        if !s.wanted.is_empty() && s.job.is_none() {
            let taken = view.admit(&mut s);
            self.bring(view, &mut s, taken);
        }
        s.wanted.clear();
        if view.images.len() != before {
            view.settle();
        }
        let mut held = None;
        s.left.clear();
        let busy = s.job.is_some();
        for i in 0..frame.draws.len() {
            let mut why = None;
            named(&s.uses, frame, i, &mut |id| {
                if s.looks.contains_key(id) && !view.images.contains_key(id) {
                    let said = if s.unread.contains(id) { Some(UNREAD) } else { (!busy).then_some(FULL) };
                    why = why.or(Some(said));
                }
            });
            let Some(why) = why else { continue };
            held.get_or_insert_with(|| frame.clone()).draws[i].hidden = true;
            let id = &frame.draws[i].layer.id;
            if let Some(why) = why.filter(|_| !s.left.iter().any(|(l, _)| l == id)) {
                s.left.push((id.clone(), why));
            }
        }
        if !std::mem::replace(&mut s.drawn, true) {
            let idle = view.sources.iter().filter(|(id, _)| s.waits(id) && !view.images.contains_key(*id));
            idle.for_each(|(_, pixels)| pixels.release());
        }
        view.shown = Some(s);
        self.judge(view, held.as_ref().unwrap_or(frame));
        Ok(held)
    }
}
