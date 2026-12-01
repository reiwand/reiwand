use super::points::Room;
use super::{
    Base, Falloff, Force, MAX_FORCES2, OscillateNumber, OscillateY, Sim, SwayFrom, System, Target, Wobble,
};
use crate::resolve::Context;

pub(super) const NONE: [f32; 4] = [0.0; 4];

fn fall(f: Falloff) -> f32 {
    match f {
        Falloff::Constant => 0.0,
        Falloff::Linear => 1.0,
        Falloff::InverseSquare => 2.0,
    }
}

pub(super) fn forces(sim: &mut Sim, s: &System, room: &Room, cx: &Context) {
    sim.remap[1] = 0;
    for (k, o) in s.forces.iter().take(MAX_FORCES2).enumerate() {
        if o.ramp == Some(super::Ramp::Linear) {
            sim.remap[1] |= 1 << k;
        }
        let pull = |kind: f32, t: &Target, v: f32| {
            let [x, y, on] = room.aim(t);
            [kind, x, y, v * on]
        };
        let reach = |r: f32, f: Falloff| [r, fall(f), 0.0, -1.0];
        let (head, a, b) = match &o.force {
            Force::Gravity { plane, depth } => {
                let [x, y] = plane.get(cx).0;
                ([1.0, x, y, depth.get(cx)], NONE, NONE)
            }
            Force::Drag(k) => ([2.0, k.get(cx), 0.0, 0.0], NONE, NONE),
            Force::Turbulence { strength, scale, speed, time_scale, mask } => {
                let [mx, my] = *mask;
                let drift = [*speed, 0.2 * time_scale, mx, my];
                ([3.0, strength.get(cx), *scale, 0.0], drift, NONE)
            }
            Force::Attractor { target, strength, radius, falloff } => {
                (pull(4.0, target, strength.get(cx)), reach(*radius, *falloff), NONE)
            }
            Force::Vortex { center, strength, radius, falloff, inner, outer, ring, axis } => {
                sim.pivots[k] = [axis[0], axis[1], axis[2], 0.0];
                let mut r = reach(*radius, *falloff);
                (r[2], r[3]) = (*inner, outer.unwrap_or(-1.0));
                let ring = ring.map_or(NONE, |g| [g.radius, g.width, g.pull, 1.0]);
                (pull(5.0, center, strength.get(cx)), r, ring)
            }
            Force::Orbit { center, strength, radius, falloff } => {
                (pull(6.0, center, strength.get(cx)), reach(*radius, *falloff), NONE)
            }
            Force::Noise(k) => ([7.0, k.get(cx), 0.0, 0.0], NONE, NONE),
            Force::NoiseField(n) => {
                let (s, p, m) = (n.strength, n.phase, n.mask);
                let up = u8::from(n.sample_y == super::SampleY::Up);
                let toward = u8::from(n.sample_depth == super::SampleDepth::Toward);
                let after = u8::from(n.clock == super::NoiseClock::AfterPrewarm);
                let senses = f32::from(up | toward << 1 | after << 2);
                ([17.0, s.min, s.max, n.scale], [p.min, p.max, n.drift, 0.0], [m[0], m[1], m[2], senses])
            }
            Force::Oscillate(w) => {
                let what = match w.what {
                    Wobble::Position => 0.0,
                    Wobble::Alpha => 1.0,
                    Wobble::Size => 2.0,
                };
                let [mx, my] = w.mask;
                let (f, g) =
                    ([w.freq[0], w.freq[1], w.scale[0], w.scale[1]], [w.phase[0], w.phase[1], mx, my]);
                let (lead, led) = match w.y {
                    OscillateY::QuarterTurn => (0.0, 0),
                    OscillateY::Lead(s) => (s, 1),
                };
                let own = u8::from(w.number == OscillateNumber::Particle);
                let floor = u8::from(w.from == Base::Floor);
                let early = u8::from(w.counted_from == SwayFrom::OneStepBeforeBirth);
                let bits = u8::from(w.shared()) | own << 1 | floor << 2 | led << 3 | early << 4;
                ([8.0, what, lead, f32::from(bits)], f, g)
            }
            Force::Cap(v) => ([9.0, v.get(cx), 0.0, 0.0], NONE, NONE),
            Force::Torque(v) => ([10.0, v.get(cx), 0.0, 0.0], NONE, NONE),
            Force::SpinDrag(v) => ([11.0, v.get(cx), 0.0, 0.0], NONE, NONE),
            Force::SlowNear(n) => (pull(12.0, &n.target, 1.0), [n.inner, n.outer, n.factor, 0.0], NONE),
            Force::KeepDistance(k) => (pull(13.0, &k.target, k.strength), [k.distance, 0.0, 0.0, 0.0], NONE),
            Force::KeepBetween(k) => {
                let [x, y, on] = room.aim(&k.to);
                (pull(14.0, &k.from, k.strength * on), [x, y, 0.0, 0.0], NONE)
            }
            Force::Remap(r) => super::tether::steady(r, room, cx),
            Force::Boids(b) => ([16.0, 0.0, 0.0, 0.0], [0.0, b.max_speed, 0.0, 0.0], NONE),
        };
        let window = o.window;
        sim.forces[4 * k..4 * k + 4].copy_from_slice(&[head, a, b, window]);
    }
}
