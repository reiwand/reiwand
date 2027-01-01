use super::census::seen;
use super::{Particle, Sim};

pub const ROPE_POINTS: usize = 4097;
pub type Strand = [f32; 12];

struct Knot {
    pos: [f32; 2],
    size: f32,
    own: f32,
    life: f32,
    near: f32,
    age: f32,
    color: [f32; 4],
}

fn knot(p: &Particle, s: &Sim) -> Knot {
    let (pos, k) = seen(p, s.depth[2]);
    let color = [p.color[0], p.color[1], p.color[2], p.color[3] * p.look[0]];
    Knot {
        pos,
        size: p.look[1] * k * s.hatch[1][0],
        own: p.size * p.look[1] * k,
        life: (p.age / p.life).min(1.0),
        near: k,
        age: p.age,
        color,
    }
}

fn curve(k: [[f32; 2]; 4], t: f32, smooth: bool) -> ([f32; 2], [f32; 2]) {
    let (t2, t3) = (t * t, t * t * t);
    let at = |i: usize| k.map(|p| p[i]);
    let one = |[p0, p1, p2, p3]: [f32; 4]| {
        if !smooth {
            return (p1 + (p2 - p1) * t, p2 - p1);
        }
        let (b, c, d) = (p2 - p0, 2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3, 3.0 * p1 - p0 - 3.0 * p2 + p3);
        (0.5 * (2.0 * p1 + b * t + c * t2 + d * t3), 0.5 * (b + c * (2.0 * t) + d * (3.0 * t2)))
    };
    let ((x, dx), (y, dy)) = (one(at(0)), one(at(1)));
    ([x, y], [dx, dy])
}

fn past(at: &impl Fn(u32) -> [f32; 2], i: u32, n: u32, up: bool) -> u32 {
    let (from, mut j) = (at(i), i);
    while if up { j + 1 < n } else { j > 0 } {
        j = if up { j + 1 } else { j - 1 };
        if at(j) != from {
            return j;
        }
    }
    i
}

fn linked(at: &impl Fn(u32) -> [f32; 2], seg: u32, n: u32, t: f32) -> ([[f32; 2]; 4], f32, bool) {
    let (a, b) = (at(seg), at(seg + 1));
    if a != b {
        return ([at(past(at, seg, n, false)), a, b, at(past(at, seg + 1, n, true))], t, false);
    }
    if t > 0.0 || seg == 0 || at(seg - 1) == a {
        return ([a; 4], 0.0, true);
    }
    let (before, after) = (at(seg - 1), at(past(at, seg + 1, n, true)));
    if after != a {
        return ([before, a, after, after], 0.0, true);
    }
    ([at(past(at, seg - 1, n, false)), before, a, a], 1.0, true)
}

pub fn strung(particles: &[Particle], s: &Sim, order: &mut Vec<(u32, u32)>, out: &mut Vec<Strand>) {
    out.resize(ROPE_POINTS, [0.0; 12]);
    out.fill([0.0; 12]);
    let [r, _, shape, most] = s.rope;
    if r == 0 {
        return;
    }
    let (sub, smooth) = (shape & 255, shape >> 8 & 1 != 0);
    let sized = shape >> 10 & 1 != 0;
    let whole = (shape >> 9 & 1 != 0).then(|| ((s.init[0][0] + s.init[0][1]) * 0.5).max(1e-6));
    let next = s.ids[1].wrapping_add(s.total());
    order.clear();
    let alive = particles.iter().enumerate().filter(|(_, p)| p.age < p.life);
    order.extend(alive.filter_map(|(i, p)| {
        let back = next.wrapping_sub(p.id);
        (back >= 1 && back <= r).then_some((back, i as u32))
    }));
    order.sort_unstable();
    let per = sub + 1;
    let n = (order.len() as u32).min(most / per + 1);
    if n < 2 {
        return;
    }
    for q in 0..(n - 1) * per + 1 {
        let seg = (q / per).min(n - 2);
        let t = (q - seg * per) as f32 / per as f32;
        let pick = |i: u32| &particles[order[i as usize].1 as usize];
        let (a, b) = (&knot(pick(seg), s), &knot(pick(seg + 1), s));
        let (k, turn, still) = linked(&|i| seen(pick(i), s.depth[2]).0, seg, n, t);
        let (pos, tan) = curve(k, turn, smooth);
        let pos = if still { a.pos } else { pos };
        let l = (tan[0] * tan[0] + tan[1] * tan[1]).sqrt();
        let mut normal = if l > 1e-6 { [-tan[1] / l, tan[0] / l] } else { [0.0, 1.0] };
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let c: [f32; 4] = std::array::from_fn(|i| mix(a.color[i], b.color[i]));
        let size = mix(a.size, b.size);
        if sized {
            let times = if size > 0.0 { mix(a.own, b.own) / size } else { 0.0 };
            normal = normal.map(|v| v * times.max(1e-6));
        }
        let (life, near) = (mix(a.life, b.life), mix(a.near, b.near).max(1e-6));
        let near = if still { -near } else { near };
        let along = whole.map_or(seg as f32 + t, |w| mix(a.age, b.age) / w);
        out[q as usize] =
            [pos[0], pos[1], normal[0], normal[1], along, size, life, near, c[0], c[1], c[2], c[3]];
    }
}
