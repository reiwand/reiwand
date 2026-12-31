use super::Sim;
use super::cloud::{Cloud, Particle};
use super::given::Asker;
use super::motion::{pcg, rand};
use super::pack::MAX_HATCH;
use super::spawn::{KEY, spawn};
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Pod, Zeroable)]
pub struct Event {
    pub pos: [f32; 2],
    pub vel: [f32; 2],
    pub color: [f32; 4],
    pub size: f32,
    pub rot: f32,
    pub id: u32,
    pub slot: u32,
    pub prev: [f32; 2],
    pub alive: u32,
    pub depth: f32,
    pub vz: f32,
    pub age: f32,
}

impl Event {
    pub(super) fn of(p: &Particle, slot: usize, prev: [f32; 2]) -> Event {
        let (pos, vel, color, size, rot, id, [depth, vz]) =
            (p.pos, p.vel, p.color, p.size, p.rot, p.id, p.depth);
        let (slot, alive) = (slot as u32, u32::from(p.age < p.life));
        Event { pos, vel, color, size, rot, id, slot, prev, alive, depth, vz, age: p.age }
    }
}

impl Cloud {
    pub(super) fn breed(
        &mut self,
        s: &Sim,
        host: Option<&Cloud>,
        points: &[[f32; 2]],
        mut asker: Option<Asker<'_>>,
    ) {
        let asker = &mut asker;
        match (s.mode[0], host) {
            (0, _) => self.over.into_iter().enumerate().for_each(|(e, lost)| {
                let first = if e == 0 { 0 } else { s.births[e - 1] };
                (first..s.births[e]).for_each(|k| {
                    let given = self.given(e, None, asker);
                    let order = s.orders[e].wrapping_add(k - first);
                    let p = spawn(s, e, s.ids[1].wrapping_add(k), points, None, order, &given);
                    self.place(s, p);
                });
                self.unplaced(e, None, lost, asker);
            }),
            (1, Some(h)) => h.spawned.iter().for_each(|ev| hatch(self, s, ev, points, asker)),
            (2, Some(h)) => h.died.iter().for_each(|ev| hatch(self, s, ev, points, asker)),
            (3, Some(h)) => {
                h.mirror.iter().filter(|ev| ev.alive != 0).for_each(|ev| hatch(self, s, ev, points, asker))
            }
            _ => {}
        }
    }
}

fn hatch(c: &mut Cloud, s: &Sim, ev: &Event, points: &[[f32; 2]], asker: &mut Option<Asker<'_>>) {
    let seed = s.ids[0];
    if rand(seed, ev.id, KEY + 16 + s.hatch[0][1] as u32) >= s.hatch[0][0] {
        return;
    }
    let mut j = 0u32;
    for e in 0..(s.counts[1] as usize).clamp(1, 8) {
        let n = match s.mode[0] {
            3 => followers(s, e, ev, seed),
            _ => s.births[e] - if e == 0 { 0 } else { s.births[e - 1] },
        };
        let steady = if s.mode[0] == 3 { first_steady(s, e, ev) } else { 0 };
        for b in 0..n.min(MAX_HATCH) {
            if c.hatched >= s.mode[2] || c.full(s) {
                c.unplaced(e, Some(ev.id), n.min(MAX_HATCH) - b, asker);
                break;
            }
            c.hatched += 1;
            let id = pcg(ev.id ^ pcg(j ^ pcg(s.ids[2])));
            let given = c.given(e, Some(ev.id), asker);
            let mut p = spawn(s, e, id, points, Some(ev), j, &given);
            let advance = if s.mode[0] == 3 { aged(s, e, ev, b, steady) } else { 0.0 };
            if advance > 0.0 {
                p.age = advance;
                p.pos = [p.pos[0] + p.vel[0] * advance, p.pos[1] + p.vel[1] * advance];
                p.depth[0] += p.depth[1] * advance;
            }
            j += 1;
            if p.age < p.life {
                c.place(s, p);
            }
        }
    }
}

const SLACK: f32 = 1e-3;

fn followers(s: &Sim, e: usize, ev: &Event, seed: u32) -> u32 {
    let (rate, dt) = (s.rates[e], s.clock[0]);
    let before = (ev.age - dt).max(0.0);
    let each = f32::from_bits(s.exact[1]);
    let steady = if s.exact[0] >> e & 1 == 1 && each > 0.0 {
        let first = ev.age - dt < dt * 0.5;
        let from = if first { 0.0 } else { before + each };
        let owed = (rate * (ev.age + each) + SLACK).floor() - (rate * from + SLACK).floor();
        let most = if first { MAX_HATCH } else { (rate * dt + SLACK).ceil() as u32 };
        (owed.max(0.0) as u32).min(most)
    } else if s.exact[0] >> e & 1 == 1 {
        let owed = (rate * ev.age + SLACK).floor() - (rate * before + SLACK).floor();
        (owed.max(0.0) as u32).min((rate * dt + SLACK).ceil() as u32)
    } else {
        (rate * dt + rand(seed, ev.id ^ pcg(s.ids[2]), KEY + 32 + e as u32)) as u32
    };
    let first = if e == 0 { 0 } else { s.births[e - 1] };
    steady + if ev.age - dt < dt * 0.5 { s.births[e] - first } else { 0 }
}

fn first_steady(s: &Sim, e: usize, ev: &Event) -> u32 {
    let (rate, dt, each) = (s.rates[e], s.clock[0], f32::from_bits(s.exact[1]));
    if each <= 0.0 || s.exact[0] >> e & 1 == 0 || ev.age - dt >= dt * 0.5 {
        return 0;
    }
    (((rate * (ev.age + each) + SLACK).floor()).max(0.0) as u32).min(MAX_HATCH)
}

fn aged(s: &Sim, e: usize, ev: &Event, b: u32, steady: u32) -> f32 {
    if b >= steady {
        return 0.0;
    }
    let (rate, each) = (s.rates[e], f32::from_bits(s.exact[1]));
    (ev.age + each - (b + 1) as f32 / rate.max(1e-6)).max(0.0)
}
