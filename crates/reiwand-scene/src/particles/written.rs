use super::births::BIRTH_WIDTH;
use super::{MAX_EMITTERS2, Particle, Sim, System};

const SPAN: usize = BIRTH_WIDTH / 2;

pub(super) fn reserve(s: &System, points: &mut Vec<[f32; 2]>) -> [u32; MAX_EMITTERS2] {
    let mut out = [0; MAX_EMITTERS2];
    for (e, em) in s.emitters.iter().take(MAX_EMITTERS2).enumerate() {
        if let Some(t) = em.table() {
            out[e] = points.len() as u32;
            points.extend(t.packed().as_chunks::<2>().0.iter().copied());
        }
    }
    out
}

pub(super) fn written(s: &Sim, e: usize, id: u32, points: &[[f32; 2]], order: u32) -> Option<Particle> {
    let [base, n, period, clock] = s.emitters[4 * e + 1];
    if s.shapes[e] != 0 || n < 1.0 {
        return None;
    }
    let n = n as u32;
    let start = base as usize + SPAN * (order % n) as usize;
    let cells = points.get(start..start + SPAN)?;
    let row = |k: usize| cells[k / 2][k % 2];
    let pass = (order / n) as f32 - (s.orders[e] / n) as f32;
    let late = (clock - (row(0) + pass * period)).max(0.0);
    let (p, q, a) = (s.emitters[4 * e + 2], s.emitters[4 * e + 3], s.emitters[4 * e]);
    let lin = |v: [f32; 2]| [p[0] * v[0] + p[2] * v[1], p[1] * v[0] + p[3] * v[1]];
    let at = lin([a[0] + row(1), a[1] + row(2)]);
    let v = lin([row(3), row(4)]);
    let vel = [v[0] + q[2], v[1] + q[3]];
    let mut out = Particle {
        pos: [at[0] + q[0], at[1] + q[1]],
        vel,
        age: 0.0,
        life: row(6),
        size: row(5) * s.hatch[1][0],
        rot: row(7),
        spin: row(8),
        frame: row(9),
        rand: row(14),
        id,
        color: [row(10), row(11), row(12), row(13)],
        host: [0; 2],
        look: [1.0; 2],
        depth: [row(15), row(16)],
        spare: [0.0; 2],
    };
    super::birth::remap(&mut out, s);
    out.pos = [out.pos[0] + out.vel[0] * late, out.pos[1] + out.vel[1] * late];
    out.depth[0] += out.depth[1] * late;
    Some(out)
}
