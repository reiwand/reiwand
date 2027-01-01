struct Cord {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) textured: f32,
    @location(3) bend: vec3<f32>,
    @location(4) scale: f32,
    @location(5) @interpolate(flat) least: f32,
    @location(6) @interpolate(flat) edge: f32,
};

fn toned(life: f32, c: vec4<f32>) -> vec4<f32> {
    let x = life * 63.0;
    let i = min(u32(x), 62u);
    let tone = mix(look.colors[i], look.colors[i + 1u], x - f32(i));
    let base = select(vec4<f32>(decode(c.rgb), c.a), c, look.tint.y > 0.5);
    return base * tone * vec4<f32>(vec3<f32>(look.shade.x * look.light.z), look.tint.x);
}

fn placed(at: vec2<f32>) -> vec4<f32> {
    let p = vec3<f32>(at, 1.0);
    return vec4<f32>(dot(look.m0.xyz, p), dot(look.m1.xyz, p), 0.0, 1.0);
}

fn slant(along: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let d = vec2<f32>(-along.y, along.x) / max(length(along), 1e-9);
    let least = min(abs(dot(d, a)) / max(length(a), 1e-9), abs(dot(d, b)) / max(length(b), 1e-9));
    return max(least, 0.25);
}

fn girth(p: vec4<f32>, i: vec4<f32>) -> f32 {
    return look.cord.x * curve(i.z) * i.y * length(p.zw) * look.tint.z * look.light.w;
}

@vertex
fn vs_rope(
    @builtin(vertex_index) v: u32,
    @location(0) a: vec4<f32>,
    @location(1) ai: vec4<f32>,
    @location(2) ac: vec4<f32>,
    @location(3) b: vec4<f32>,
    @location(4) bi: vec4<f32>,
    @location(5) bc: vec4<f32>,
) -> Cord {
    var out: Cord;
    out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    if ai.w <= 0.0 || bi.w == 0.0 {
        return out;
    }
    let far = (v & 1u) == 1u;
    let side = f32(v >> 1u) - 0.5;
    let p = select(a, b, far);
    let i = select(ai, bi, far);
    let sized = look.cord.w > 1.5;
    let times = length(p.zw);
    let normal = select(p.zw, p.zw / times, abs(times - 1.0) > 1e-4);
    var width = look.cord.x * curve(i.z) * i.y;
    var drawn = width;
    if sized {
        width *= times * look.tint.z;
        out.least = 1.0 / slant(b.xy - a.xy, a.zw, b.zw);
        let ends = vec2<f32>(girth(a, ai), girth(b, bi));
        let thin = ends < vec2<f32>(out.least);
        out.edge = select(0.0, 1.0, thin.x != thin.y && abs(ends.x - ends.y) > 1e-3);
        drawn = max(width, (1.0 + 0.03 * out.edge) * out.least / max(look.light.w, 1e-6));
    }
    out.position = placed(p.xy + normal * side * drawn);
    out.color = toned(i.z, select(ac, bc, far));
    out.uv = vec2<f32>(i.x * look.cord.y + look.cord.z, select(side + 0.5, side * drawn * look.light.w, sized));
    out.textured = look.cord.w;
    out.bend = across(normal, width);
    out.scale = abs(i.w);
    return out;
}

fn catmull(p0: vec2<f32>, p1: vec2<f32>, p2: vec2<f32>, p3: vec2<f32>, t: f32) -> array<vec2<f32>, 2> {
    let b = p2 - p0;
    let c = 2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3;
    let d = 3.0 * p1 - p0 - 3.0 * p2 + p3;
    return array(0.5 * (2.0 * p1 + b * t + c * t * t + d * t * t * t), 0.5 * (b + c * (2.0 * t) + d * (3.0 * t * t)));
}

@vertex
fn vs_long(
    @builtin(vertex_index) v: u32,
    @builtin(instance_index) n: u32,
    @location(0) p: vec2<f32>,
    @location(1) sp: vec2<f32>,
    @location(3) a: vec2<f32>,
    @location(4) sa: vec2<f32>,
    @location(5) ca: vec4<f32>,
    @location(6) b: vec2<f32>,
    @location(7) sb: vec2<f32>,
    @location(8) cb: vec4<f32>,
    @location(9) q: vec2<f32>,
    @location(10) sq: vec2<f32>,
    @location(11) ka: f32,
    @location(12) kb: f32,
    @location(13) sn: vec2<f32>,
    @location(14) cn: vec4<f32>,
) -> Cord {
    var out: Cord;
    out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    let k = max(u32(look.extra.z), 1u);
    let j = n % k;
    if f32(j + 1u) >= look.extra.y || sa.x <= 0.0 || sb.x <= 0.0 || all(a == b) {
        return out;
    }
    let p0 = select(a, p, j > 0u && sp.x > 0.0);
    let p3 = select(b, q, f32(j + 2u) < look.extra.y && sq.x > 0.0);
    let t = f32(v >> 1u) / (look.strand.x + 1.0);
    let c = catmull(p0, a, b, p3, t);
    let way = normalize(select(b - a, c[1], length(c[1]) > 1e-4));
    let side = f32(v & 1u) - 0.5;
    let now = look.turn.w > 0.5;
    let s = select(mix(sa, sb, t), vec2<f32>(sn.x * mix(ka, kb, t), sn.y), now);
    let width = s.x * curve(s.y) * look.tint.z * look.extra.w;
    out.position = placed(c[0] + vec2<f32>(-way.y, way.x) * side * width);
    let fade = 1.0 - (f32(j) + t) / max(look.extra.y - 1.0, 1.0);
    out.color = toned(s.y, select(mix(ca, cb, t), cn, now)) * vec4<f32>(1.0, 1.0, 1.0, fade);
    out.uv = vec2<f32>((f32(j) + t) / max(look.extra.y - 1.0, 1.0) * look.strand.y + look.strand.z, side + 0.5);
    out.textured = look.strand.w;
    out.bend = across(vec2<f32>(-way.y, way.x), width);
    out.scale = mix(ka, kb, t);
    return out;
}

fn lane(in: Cord) -> vec3<f32> {
    if in.textured < 1.5 {
        return vec3<f32>(in.uv.y, 1.0, 0.0);
    }
    let wide = max(in.bend.z, in.least);
    let at = select(in.uv.y / wide + 0.5, 0.5, in.bend.z < in.least);
    let y = in.uv.y - select(0.0, 0.008 * in.least * in.edge, in.bend.z < 1.01 * in.least);
    let out = y > 0.5 * wide || y <= -0.5 * wide;
    return vec3<f32>(at, min(in.bend.z / in.least, 1.0), select(0.0, 1.0, out));
}

fn corded(in: Cord) -> vec4<f32> {
    let lay = lane(in);
    let q = vec2<f32>(in.uv.x, in.uv.y / max(in.least, 1.0));
    let d = vec4<f32>(dpdx(q), dpdy(q));
    if lay.z > 0.0 || hidden(in.position.xy, in.scale) {
        discard;
    }
    var s = textureSample(sprite, samp, vec2<f32>(fract(in.uv.x), lay.x));
    if in.textured > 1.5 && in.bend.z < 1.01 * in.least {
        s = textureSampleGrad(sprite, samp, vec2<f32>(fract(in.uv.x), clamp(lay.x, 0.0, 1.0)), d.xy, d.zw);
    }
    if look.tint.y > 0.5 {
        s = vec4<f32>(encode(s.rgb), s.a);
    }
    let soft = vec4<f32>(1.0, 1.0, 1.0, 1.0 - smoothstep(0.6, 1.0, abs(lay.x * 2.0 - 1.0)));
    let c = select(soft, s, fract(in.textured * 0.5) > 0.25 && look.tint.w > 0.5) * in.color;
    return vec4<f32>(c.rgb * c.a, c.a) * lay.y;
}

@fragment
fn fs_cord(in: Cord) -> @location(0) vec4<f32> {
    return corded(in);
}
