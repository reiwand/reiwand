struct Segment {
    mid: vec2<f32>,
    axis: vec2<f32>,
    long: f32,
    speed: f32,
};

fn hull_corner(v: u32) -> vec2<f32> {
    let lo = look.hull[0];
    let hi = look.hull[1];
    var at = array<vec2<f32>, 8>(
        vec2<f32>(lo.y + hi.w, lo.y),
        vec2<f32>(hi.x, hi.x - hi.w),
        vec2<f32>(lo.z - lo.y, lo.y),
        vec2<f32>(hi.x, hi.z - hi.x),
        vec2<f32>(lo.x, lo.z - lo.x),
        vec2<f32>(hi.z - hi.y, hi.y),
        vec2<f32>(lo.x, lo.x - lo.w),
        vec2<f32>(hi.y + lo.w, hi.y),
    );
    return at[min(v, 7u)];
}

fn segment_end(at: vec3<f32>, h: vec3<f32>) -> vec2<f32> {
    if look.deep.w < 0.5 {
        return at.xy + h.xy;
    }
    let lowest = look.deep.w - look.deep.x + 0.001;
    var e = at + h;
    if e.z < lowest {
        e = at + h * clamp((lowest - at.z) / min(h.z, -1e-9), 0.0, 1.0);
    }
    return look.deep.yz + (e.xy - look.deep.yz) * look.deep.x / (look.deep.x + e.z);
}

fn segment(a: vec4<f32>, d: vec4<f32>, size: f32, k: f32, angle: f32, relative: bool) -> Segment {
    let deep = look.deep.w > 0.5;
    let at = vec3<f32>(a.xy, select(0.0, d.x, deep));
    let v = vec3<f32>(a.zw, select(0.0, d.y, deep));
    let speed = length(v);
    let side = select(1.0, size / max(k, 1e-6), relative);
    let long = side * clamp(look.trail.x * speed, look.shade.z, look.shade.w);
    let own = vec2<f32>(cos(radians(angle)), sin(radians(angle)));
    let dir = select(vec3<f32>(own, 0.0), v / max(speed, 1e-9), speed > 0.0);
    let back = segment_end(at, dir * (-0.5 * long));
    let front = segment_end(at, dir * (0.5 * long));
    let span = front - back;
    let l = length(span);
    let axis = select(own, span / max(l, 1e-9), l > 1e-6);
    return Segment(0.5 * (back + front), axis, select(l, l / max(size, 1e-6), relative), speed);
}

fn cover(size: f32, sides: vec2<f32>, tail: f32, upright: bool, squash: vec2<f32>) -> vec3<f32> {
    let long = select(vec2<f32>(size * sides.x + tail, size * sides.y), vec2<f32>(size * sides.x, size + tail), upright);
    let px = clamp(abs(long * squash) * look.light.w, vec2<f32>(0.0), vec2<f32>(1.0));
    return vec3<f32>(1.0 / max(px, vec2<f32>(1e-4)), px.x * px.y);
}

fn frame_mix(b: vec4<f32>, c: vec4<f32>, t: f32) -> vec3<f32> {
    let n = max(look.atlas.x * look.atlas.y, 1.0);
    var f = c.y;
    var last = false;
    switch u32(look.atlas.z) {
        case 1u: {
            f = c.y + b.x * look.atlas.w;
        }
        case 2u: {
            let again = look.shade.y > 1.0;
            f = select(min(c.y + t * n, n - 0.001), c.y + fract(t * look.shade.y) * n, again);
            let end = select(n, floor(c.y) + n, again);
            last = floor(f) + 1.0 >= end && t * look.shade.y >= look.shade.y - 1.0;
        }
        case 3u: {
            f = floor(c.z * n);
        }
        default: {}
    }
    return vec3<f32>(floor(f) % n, select(floor(f) + 1.0, floor(f), last) % n, fract(f) * look.trail.w);
}

struct Laid {
    at: vec2<f32>,
    turn: vec2<f32>,
    size: f32,
    tail: f32,
    lead: f32,
    sides: vec2<f32>,
    squash: vec2<f32>,
    grow: vec2<f32>,
    mid: vec2<f32>,
    tall: bool,
    stood: bool,
    upright: bool,
};

fn wide(corner: vec2<f32>, size: f32, sides: vec2<f32>, tail: f32, tall: bool) -> vec2<f32> {
    let long = vec2<f32>(mix(-0.5 * size * sides.x - tail, 0.5 * size * sides.x, corner.x), (corner.y - 0.5) * size * sides.y);
    return select(long, vec2<f32>((corner.x - 0.5) * size * sides.x, mix(-0.5 * size, 0.5 * size + tail, corner.y)), tall);
}

fn lay(l: Laid, corner: vec2<f32>, f: f32) -> vec2<f32> {
    var q = wide(corner, l.size, l.sides, l.tail, l.tall) * l.squash * f;
    q = l.mid + (q - l.mid) * l.grow;
    let off = select(select(q, q - l.mid, l.stood), vec2<f32>(-q.y, q.x), l.upright);
    return l.at + l.turn * (off.x + l.lead) + vec2<f32>(-l.turn.y, l.turn.x) * off.y;
}

fn in_pixels(at: vec2<f32>) -> vec2<f32> {
    let p = vec3<f32>(at, 1.0);
    return vec2<f32>(0.5 + 0.5 * dot(look.m0.xyz, p), 0.5 - 0.5 * dot(look.m1.xyz, p)) * vec2<f32>(look.m0.w, look.m1.w);
}

fn square(v: u32) -> vec2<f32> {
    let at = select(v, (0xacc5u >> (2u * v)) & 3u, look.hull[1].x > 0.0);
    return vec2<f32>(f32(at & 1u), f32(at >> 1u));
}

fn one_pixel(middle: vec2<f32>, corner: vec2<f32>) -> vec4<f32> {
    let at = (in_pixels(middle) + corner - 0.5) / vec2<f32>(look.m0.w, look.m1.w);
    return vec4<f32>(2.0 * at.x - 1.0, 1.0 - 2.0 * at.y, 0.0, 1.0);
}

fn inner(first: vec2<f32>, row: f32, x: vec2<f32>, y: vec2<f32>, lo: vec4<f32>, hi: vec4<f32>) -> vec4<f32> {
    let across = first.x + vec4<f32>(0.0, 1.0, 2.0, 3.0);
    let down = first.y + row;
    let area = x.x * y.y - x.y * y.x;
    let u = (across * y.y - down * y.x) / area;
    let v = (x.x * down - x.y * across) / area;
    let box = min(min(u - lo.x, hi.x - u), min(v - lo.y, hi.y - v));
    let sum = u + v;
    let gap = u - v;
    return min(box, min(min(sum - lo.z, hi.z - sum), min(gap - lo.w, hi.w - gap)));
}

fn missed(l: Laid) -> bool {
    let cut = look.hull[1].x > 0.0;
    let lo = select(vec4<f32>(0.0, 0.0, 0.0, -1.0), look.hull[0], cut);
    let hi = select(vec4<f32>(1.0, 1.0, 2.0, 1.0), look.hull[1], cut);
    let at = in_pixels(lay(l, vec2<f32>(0.0), 1.0));
    let x = in_pixels(lay(l, vec2<f32>(1.0, 0.0), 1.0)) - at;
    let y = in_pixels(lay(l, vec2<f32>(0.0, 1.0), 1.0)) - at;
    let reach = 0.5 * (abs(x) * (hi.x - lo.x) + abs(y) * (hi.y - lo.y));
    let area = x.x * y.y - x.y * y.x;
    if min(reach.x, reach.y) >= 1.0 || abs(area) < 1e-9 {
        return false;
    }
    let first = floor(at + 0.5 * (x * (lo.x + hi.x) + y * (lo.y + hi.y)) - 0.5) - 0.5 - at;
    let inside = max(
        max(inner(first, 0.0, x, y, lo, hi), inner(first, 1.0, x, y, lo, hi)),
        max(inner(first, 2.0, x, y, lo, hi), inner(first, 3.0, x, y, lo, hi)),
    );
    return all(inside < vec4<f32>(0.0));
}

fn smallest(f: f32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    if look.extra.x > 0.5 {
        let r = rects[min(u32(f), 255u)];
        let edge = min(0.5 / vec2<f32>(textureDimensions(sprite)), r.zw * 0.5);
        return textureSampleGrad(sprite, samp, r.xy + clamp(uv * r.zw, edge, r.zw - edge), dx * r.zw, dy * r.zw);
    }
    let cells = vec2<f32>(max(look.atlas.x, 1.0), max(look.atlas.y, 1.0));
    let at = vec2<f32>(f % cells.x, floor(f / cells.x));
    return textureSampleGrad(sprite, samp, (at + uv) / cells, dx / cells, dy / cells);
}
