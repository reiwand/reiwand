use super::aim::Aim;
use super::fit::{Fit, fit as fit_into};
use super::points::{Place, Room, bare, spot};
use super::tune::tuned;
use super::{Flock, MAX_EMITTERS, MAX_PREWARM, Moment, Placement, Swarm, System, WARM};
use crate::resolve::Context;
use crate::{Affine, Content, Draw, Frame, Quality};
use std::cell::RefCell;

impl Swarm {
    fn plan(
        &mut self,
        (systems, flock): (&[System], &Flock),
        cx: &Context,
        now: f64,
        (d, all): (&Draw, &Frame),
        q: Quality,
    ) {
        let (root, canvas, view, p) = (&systems[flock.system], cx.canvas, cx.view, cx.pointer);
        let layer = flock.layer.as_ref().map(|_| d.layer);
        let lift = d.world.then(Affine::translate([-d.origin[0] * canvas[0], -d.origin[1] * canvas[1]]));
        let world = root.space == Placement::World;
        let (base, to_sim) =
            if world { (lift, Affine::IDENTITY) } else { (Affine::IDENTITY, lift.inverse()) };
        let [x, y] = to_sim.apply([view[0] + p.smooth[0] * view[2], view[1] + p.smooth[1] * view[3]]);
        let cursor = [x, y, f32::from(u8::from(p.inside))];
        let home = to_sim.apply([canvas[0] / 2.0, canvas[1] / 2.0]);
        let drift = bare(to_sim).apply([p.velocity[0] * view[2], p.velocity[1] * view[3]]);
        let tune = tuned(cx, layer, root);
        let share = q.particles() * tune.count;
        self.scale = f64::from(tune.time_scale);
        let mut places = std::mem::take(&mut self.places);
        places.clear();
        let me = std::ptr::from_ref(self).addr();
        let dt = self.clock.map_or(0.0, |c| (now - c) as f32);
        self.moves.resize(flock.parts.len(), [[0.0; 6]; MAX_EMITTERS]);
        for (k, part) in flock.parts.iter().enumerate() {
            let s = &systems[part.system];
            let host = part.host.map(|h| (h, &systems[flock.parts[h].system]));
            let link = host.and_then(|(_, h)| h.children.get(part.link));
            let own = layer.filter(|_| k == 0);
            let (frame, anchor, held_at) = match (host, link) {
                (Some((h, hs)), Some(c)) => {
                    let rel = Affine::translate(c.offset)
                        .then(Affine::rotate(c.angle))
                        .then(Affine::scale([c.scale; 2]));
                    let held: &Place = &places[h];
                    match c.on {
                        Moment::Static => {
                            let origin = spot(cx, layer.filter(|_| h == 0), hs, 0).unwrap_or_default();
                            let frame = held.frame.then(Affine::translate(origin)).then(rel);
                            (frame, frame, frame)
                        }
                        _ => (bare(held.frame).then(rel), held.frame, held.frame.then(rel)),
                    }
                }
                _ => (base, base, base),
            };
            let hatched = link.is_some_and(|c| c.on != Moment::Static);
            let ends = (cursor, home);
            let mut room = Room::new(cx, s, (anchor, to_sim), ends, own);
            places.push(Place { frame: held_at, points: room.points });
            if let Some((h, hs)) = host.filter(|_| link.is_some_and(|c| c.points_from)) {
                room.lend(cx, hs, &places[h].points);
            }
            let sim = &mut self.frames[k];
            *sim = self.bases[k];
            super::bound::bound(sim, s, cx);
            let peak = super::tune::instance(layer).map_or(1.0, super::Instance::peak);
            sim.ids[3] =
                ((s.capacity as f32 * share) as u32).clamp(1, ((s.capacity as f32 * peak) as u32).max(1));
            sim.init[0][0] *= tune.life;
            sim.init[0][1] *= tune.life;
            [2, 3].iter().for_each(|&i| sim.init[0][i] *= tune.speed);
            [0, 1].iter().for_each(|&i| sim.init[4][i] *= tune.speed);
            sim.init[5].iter_mut().for_each(|v| *v *= tune.speed);
            if let Some(c) = &s.init.inherit {
                let [x, y, on] = room.aim(&c.from);
                let key = me + 16 * k;
                let v = match c.from {
                    super::Target::Follow(_) => drift.map(|v| v * on),
                    _ => cx.velocity(key, [x, y]),
                };
                (sim.init[9][0], sim.init[9][1]) = (v[0], v[1]);
            }
            let aim = Aim { frame, room: &room, hatched, cursor, drift, share };
            self.aim(k, s, cx, &aim);
            let fit = Fit { frame, to_sim, room: &room, hatched, draws: all, dt };
            fit_into(&mut self.frames[k], s, &fit, cx, &mut self.moves[k]);
            let sim = &mut self.frames[k];
            super::drive::forces(sim, s, &room, cx);
            super::walls::colliders(sim, s, anchor);
            super::walls::layered(sim, s, all, to_sim);
            sim.flock[2] = q as u32 + 1;
        }
        self.places = places;
        (self.beat, self.buttons) = (cx.audio.beat, p.buttons);
        let due = self.due(systems, flock);
        let (n, dt, warming) = match self.clock {
            None => {
                let held = self
                    .seeked
                    .filter(|t| now <= *t + 1e-9)
                    .map_or(0.0, |_| (now.max(0.0) * self.scale) as f32);
                let own = super::warmth::own(systems, flock);
                let most = own.iter().copied().fold(0.0, f32::max);
                let warm = (most + held).min(MAX_PREWARM);
                match warm > 0.0 && (most > 0.0 || warm >= WARM) {
                    true => {
                        let n = ((warm / WARM).round() as usize).clamp(1, self.warm);
                        let share = n as f32 * WARM / warm;
                        let late = |w: &f32| f64::from((warm - (w + held).min(MAX_PREWARM)) * share);
                        self.late = own.iter().map(late).collect();
                        (n, WARM, true)
                    }
                    false => (1, self.unit(), false),
                }
            }
            Some(last) => {
                let (n, dt) = self.span(due, now - last);
                (n, dt, false)
            }
        };
        (self.warming, self.clock) = (warming, Some(now));
        if n > 0 {
            self.steps.clear();
            self.overs.clear();
            self.stamp += 1;
            (0..n).for_each(|_| self.step(systems, flock, dt));
        }
        let due = self.due(systems, flock);
        cx.note(self.wake(due));
    }
}

pub(crate) fn plan(
    swarms: &RefCell<Vec<Swarm>>,
    (systems, flocks): (&[System], &[Flock]),
    cx: &Context,
    frame: &Frame,
    quality: Quality,
    now: f64,
) {
    let mut swarms = swarms.borrow_mut();
    for (i, (flock, swarm)) in flocks.iter().zip(swarms.iter_mut()).enumerate() {
        let shown =
            |d: &&Draw| !d.hidden && matches!(d.content, Content::Particles { flock: f, .. } if f == i);
        if let Some(d) = frame.draws.iter().find(shown) {
            swarm.plan((systems, flock), cx, now, (d, frame), quality);
        }
    }
}
