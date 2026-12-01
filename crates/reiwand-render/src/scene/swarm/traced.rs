use super::kit::Look;
use reiwand_scene::{Affine, Lean, Particle};

pub(super) struct Drawn {
    pub(super) canvas: [f32; 2],
    pub(super) size: f32,
    pub(super) rotation: f32,
    pub(super) color: [f32; 4],
}

fn mix(a: f32, b: f32, x: f32) -> f32 {
    a + (b - a) * x
}

fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
    x.max(lo).min(hi)
}

fn decode(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn encode(c: f32) -> f32 {
    if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

fn curve(look: &Look, t: f32) -> f32 {
    let x = t * 63.0;
    let i = (x as usize).min(62);
    let at = |i: usize| look.sizes[i / 4][i % 4];
    mix(at(i), at(i + 1), x - i as f32)
}

pub(super) fn drawn(
    look: &Look,
    p: &Particle,
    (canvas, lean, pixeled): (Affine, Option<Lean>, bool),
) -> Option<Drawn> {
    let (deep, trail, shade, turn) = (look.deep, look.trail, look.shade, look.turn);
    let far = deep[0] + p.depth[0];
    let perspective = deep[3] > 0.5;
    if p.age >= p.life || (perspective && far <= deep[3]) {
        return None;
    }
    let t = clamp(p.age / p.life, 0.0, 1.0);
    let k = if perspective { deep[0] / far } else { 1.0 };
    let center = [0, 1].map(|i| deep[1 + i] + (p.pos[i] - deep[1 + i]) * k);
    let size = p.size * curve(look, t) * look.tint[2] * p.look[1] * k;
    let motion = (trail[2] - 2.0).abs() < 0.5 && perspective;
    let seen = match motion {
        true => [0, 1].map(|i| k * p.vel[i] - (center[i] - deep[1 + i]) * p.depth[1] / far),
        false => p.vel,
    };
    let speed = seen[0].hypot(seen[1]);
    let heading = seen.map(|v| v / speed.max(1e-9));
    let relative = trail[1] > 0.5;
    let turned = !relative && shade[2] > 0.0 && shade[2] == shade[3];
    let near = if trail[2] > 0.5 && trail[2] < 1.5 && !relative { k } else { 1.0 };
    let reach = clamp(trail[0] * speed * near, shade[2] * near, shade[3] * near);
    let mut tail = if turned || speed <= 0.0 { 0.0 } else { reach };
    let driven = (tail > 0.0 || turned || relative || turn[0] == 1.0) && speed > 0.0;
    let mut axis = [p.rot.to_radians().cos(), p.rot.to_radians().sin()];
    axis = if driven { heading } else { axis };
    let sides = if look.tilt[2][1] > 0.0 { [look.tilt[2][1], look.tilt[2][2]] } else { [1.0; 2] };
    let upright = driven && sides[1] > sides[0];
    if turn[0] == 2.0 {
        axis = [(turn[1] - turn[2]).cos(), (turn[1] - turn[2]).sin()];
    }
    let x = t * 63.0;
    let i = (x as usize).min(62);
    let tone: [f32; 4] = std::array::from_fn(|c| mix(look.colors[i][c], look.colors[i + 1][c], x - i as f32));
    let base = match look.tint[1] > 0.5 {
        true => p.color,
        false => [decode(p.color[0]), decode(p.color[1]), decode(p.color[2]), p.color[3]],
    };
    let light = if pixeled { 1.0 } else { shade[0] };
    let gain = [light, light, light, look.tint[0] * p.look[0]];
    let shaded: [f32; 4] = std::array::from_fn(|c| base[c] * tone[c] * gain[c]);
    if relative {
        tail = size * (reach - 1.0);
    }
    let long = match upright {
        true => [size * sides[0], size + tail],
        false => [size * sides[0] + tail, size * sides[1]],
    };
    let px = long.map(|v| clamp(v.abs() * look.light[3], 0.0, 1.0));
    let spun = axis[1].atan2(axis[0]) + turn[2] + if upright { std::f32::consts::FRAC_PI_2 } else { 0.0 };
    let placed = canvas.apply(center);
    Some(Drawn {
        canvas: lean.map_or(placed, |l| l.apply(placed)),
        size: size * crate::scene::item::scale_of(canvas),
        rotation: spun.to_degrees(),
        color: [encode(shaded[0]), encode(shaded[1]), encode(shaded[2]), shaded[3] * px[0] * px[1]],
    })
}
