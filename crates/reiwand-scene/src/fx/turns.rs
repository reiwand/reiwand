use super::Descriptor;
use crate::Quality;

pub const NEAR: f64 = 32_768.0;
pub const SEEDED: f64 = 262_144.0;
pub const WIDE: f64 = 1_048_576.0;
const LONG: f64 = 65_536.0;
const WHOLE: f64 = 250.0;

pub(crate) fn room(id: &str) -> usize {
    match id {
        "clouds" => 12,
        "fire" => 8,
        "displace" => 2,
        "depth_parallax" | "flow" | "glitch" | "god_rays" | "light_shafts" | "reflection" | "vhs"
        | "water_ripple" => 1,
        _ => 0,
    }
}

pub(crate) fn step(x: f64) -> f64 {
    (x + (x.abs() * 6e-8).clamp(1e-6, 1e-3)).floor()
}

fn fold(x: f64, period: f64) -> f32 {
    let (left, whole) = (x.rem_euclid(period) as f32, period as f32);
    if left >= whole { whole.next_down() } else { left }
}

fn turn(x: f64) -> f32 {
    fold(x, 1.0)
}

fn shot(x: f64, count: f64) -> f32 {
    (step(x) % count) as f32
}

fn cell(x: f64, span: f64) -> [f32; 2] {
    let whole = x.floor();
    [(whole - span * (whole / span + 0.5).floor()) as f32, fold(x, 1.0)]
}

fn cells([x, y]: [f64; 2], span: f64) -> [f32; 4] {
    let ([i, f], [j, g]) = (cell(x, span), cell(y, span));
    [i, j, f, g]
}

fn octaves(out: &mut [[f32; 4]], drift: [f64; 2], span: f64) {
    let (mut d, mut s) = (drift, span);
    for slot in out {
        *slot = cells(d, s);
        (d, s) = ([1.6 * d[0] - 1.2 * d[1], 1.2 * d[0] + 1.6 * d[1]], s * 2.0);
    }
}

impl Descriptor {
    pub fn width(&self) -> usize {
        self.params.len() + if self.key == 0 { room(&self.id) } else { 0 }
    }

    pub fn turns(&self, slots: &mut [[f32; 4]], t: f64, quality: Quality) {
        if self.key != 0 {
            return;
        }
        let (given, out) = slots.split_at_mut(self.params.len());
        let row = |i: usize| given[i].map(f64::from);
        let (p, q) = (|i: usize| row(i)[0], row);
        match self.id.as_str() {
            "clouds" => {
                let ([x, y, ..], size) = (q(6), p(5));
                let ([x, y], rise) = ([-x * t / size, -y * t / size], 0.02 * t);
                octaves(&mut out[..2], [x, y + rise], NEAR);
                octaves(&mut out[2..4], [x, y - rise], NEAR);
                octaves(&mut out[4..12], [x, y], NEAR);
            }
            "depth_parallax" => out[0] = [turn(t / 17.0), turn(t / 23.0), 0.0, 0.0],
            "displace" => {
                let [x, y] = [q(4)[0] * t * p(2), q(4)[1] * t * p(2)];
                (out[0], out[1]) = ([turn(x), turn(y), 0.0, 0.0], cells([4.0 * x, 4.0 * y], NEAR));
            }
            "fire" => {
                let x = t * p(0);
                octaves(&mut out[..3], [0.0, 2.0 * x], WIDE);
                octaves(&mut out[3..6], [0.0, 1.5 * x], WIDE);
                octaves(&mut out[6..8], [0.0, 3.0 * x], WIDE);
            }
            "flow" => out[0][0] = turn(t * p(2)),
            "glitch" => out[0] = [shot(t / p(2), 4096.0), shot(t * p(8), 4096.0), 0.0, 0.0],
            "god_rays" => out[0] = cells([1.7 * t, 1.3 * t], NEAR),
            "light_shafts" => {
                let ([i, f], [j, g]) = (cell(t * p(9), NEAR), cell(1.7 * t * p(9), NEAR));
                out[0] = [i, f, j, g];
            }
            "reflection" => out[0][0] = turn(t * p(5)),
            "vhs" => {
                let x = t * p(1);
                let roll = turn(x * 2.0 / std::f64::consts::TAU);
                out[0] = [turn(0.13 * x), shot(24.0 * x, LONG), shot(30.0 * x, LONG), roll];
            }
            "water_ripple" => out[0][0] = fold(t, 4096.0),
            _ => self.own_turns(given, t, quality),
        }
    }

    fn own_turns(&self, given: &mut [[f32; 4]], t: f64, quality: Quality) {
        let p: [[f64; 4]; 12] = std::array::from_fn(|i| given.get(i).map_or([0.0; 4], |r| r.map(f64::from)));
        let moved = |i: usize| t * p[i][0];
        let mut put = |i: usize, v: [f32; 3]| given[i][1..].copy_from_slice(&v);
        match self.id.as_str() {
            "caustics" => {
                let web = |x: f64| [0.3 * x, -0.25 * x, 0.2 * x].map(|v| cell(v, SEEDED));
                let ([a, b, c], [d, e, f]) = (web(moved(2)), web(1.3 * moved(2)));
                put(1, [a[0], a[1], b[0]]);
                put(2, [b[1], c[0], c[1]]);
                put(3, [d[0], d[1], e[0]]);
                put(4, [e[1], f[0], f[1]]);
            }
            "electric" => {
                let hz = if quality == Quality::Q0 { 15.0 } else { 30.0 };
                let x = step(t * hz) / hz * p[5][0];
                put(5, [(x / WHOLE).floor() as f32, fold(x, WHOLE), 0.0]);
            }
            "film_grain" => put(2, [shot(moved(2), 256.0), 0.0, 0.0]),
            "glitter" => put(2, [shot(moved(2), 512.0), 0.0, 0.0]),
            "iris" => {
                let [i, f] = cell(moved(4), NEAR);
                put(4, [i, f, 0.0]);
            }
            "pulse" => {
                let [i, f] = cell(moved(6), SEEDED);
                put(1, [turn(moved(1)), i, f]);
            }
            "scroll" => {
                let axis = |k: usize| {
                    let (moved, repeats) = (p[0][k] * t, p[k + 1][0] > 0.5);
                    if repeats { turn(moved) } else { moved.clamp(-4.0, 4.0) as f32 }
                };
                given[0][2..].copy_from_slice(&[axis(0), axis(1)]);
            }
            "shake" => {
                let ([i, f], [j, g]) = (cell(moved(1), NEAR), cell(7.0 * moved(1), NEAR));
                put(1, [i, f, 0.0]);
                put(3, [j, g, 0.0]);
            }
            "shine" => put(5, [fold(moved(5) + p[7][0], 1.0 + p[6][0]), 0.0, 0.0]),
            "spin" => put(2, [(moved(2) / 360.0).floor() as f32, fold(moved(2), 360.0), 0.0]),
            "sway" if p[9][0] > 0.5 => {
                let all = |by: [f64; 3]| by.map(|k| turn(moved(1) * k));
                put(1, all([1.0, 1.63, 2.71]));
                put(2, all([4.37, 0.83, 1.37]));
                put(3, all([2.29, 3.91, 0.0]));
            }
            "sway" => put(1, [turn(moved(1)), turn(1.7 * moved(1)), 0.0]),
            "water_rings" => put(2, [turn(moved(2) / p[1][0]), 0.0, 0.0]),
            "waves" => put(2, [turn(moved(2)), 0.0, 0.0]),
            _ => {}
        }
    }
}
