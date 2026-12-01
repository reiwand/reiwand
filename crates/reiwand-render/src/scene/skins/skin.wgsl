struct Bones { m: array<vec4<f32>, 768> };
struct Pieces { box_size: vec4<f32>, lift: vec4<f32>, mode: vec4<f32>, data: array<vec4<f32>, 384> };
struct In {
    @builtin(vertex_index) index: u32,
    @builtin(instance_index) order: u32,
    @location(0) pos: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) joints: vec4<f32>,
    @location(3) weights: vec4<f32>,
    @location(4) piece: f32,
};
struct Out { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) color: vec4<f32> };
struct Solid { @location(0) color: vec4<f32>, @builtin(frag_depth) depth: f32 };

const ORDER: f32 = 2.384185791e-7;

@group(0) @binding(0) var<uniform> bones: Bones;
@group(0) @binding(1) var<uniform> pieces: Pieces;
@group(0) @binding(2) var morphs: texture_2d<f32>;
@group(0) @binding(3) var picture: texture_2d<f32>;
@group(0) @binding(4) var smp: sampler;
@group(0) @binding(5) var picture1: texture_2d<f32>;
@group(0) @binding(6) var picture2: texture_2d<f32>;
@group(0) @binding(7) var picture3: texture_2d<f32>;

fn delta(at: u32) -> vec3<f32> {
    return textureLoad(morphs, vec2<i32>(i32(at % 2048u), i32(at / 2048u)), 0).xyz;
}

fn to_stored(v: vec3<f32>) -> vec3<f32> {
    return select(1.055 * pow(v, vec3<f32>(1.0 / 2.4)) - 0.055, v * 12.92, v <= vec3<f32>(0.0031308));
}

fn to_linear(v: vec3<f32>) -> vec3<f32> {
    return select(pow((v + 0.055) / 1.055, vec3<f32>(2.4)), v / 12.92, v <= vec3<f32>(0.04045));
}

fn stored_at(t: texture_2d<f32>, at: vec2<i32>) -> vec4<f32> {
    let c = textureLoad(t, clamp(at, vec2<i32>(0), vec2<i32>(textureDimensions(t)) - vec2<i32>(1)), 0);
    return vec4<f32>(to_stored(c.rgb), c.a);
}

fn tap(t: texture_2d<f32>, uv: vec2<f32>) -> vec4<f32> {
    if pieces.mode.x < 0.5 {
        let c = textureSample(t, smp, uv);
        return select(c, vec4<f32>(to_linear(c.rgb), c.a), u32(pieces.mode.y + 0.5) == 1u);
    }
    let at = uv * vec2<f32>(textureDimensions(t)) - 0.5;
    let f = fract(at);
    let i = vec2<i32>(floor(at));
    let top = mix(stored_at(t, i), stored_at(t, i + vec2<i32>(1, 0)), f.x);
    let bottom = mix(stored_at(t, i + vec2<i32>(0, 1)), stored_at(t, i + vec2<i32>(1, 1)), f.x);
    let c = mix(top, bottom, f.y);
    return vec4<f32>(to_linear(c.rgb), c.a);
}

fn shade(c: vec4<f32>) -> vec4<f32> {
    let looks = u32(pieces.mode.y + 0.5);
    let shown = select(to_stored(c.rgb), c.rgb, looks == 3u);
    return select(vec4<f32>(c.rgb * c.a, c.a), vec4<f32>(to_linear(shown * c.a), c.a), looks >= 2u);
}

@vertex
fn vs_skin(v: In) -> Out {
    let k = u32(v.piece) * 6u;
    let local = v.index - u32(pieces.data[k].x);
    var p = v.pos;
    for (var s = 1u; s < 5u; s++) {
        let pair = pieces.data[k + s];
        if pair.y != 0.0 {
            p += delta(u32(pair.x) + local) * pair.y;
        }
        if pair.w != 0.0 {
            p += delta(u32(pair.z) + local) * pair.w;
        }
    }
    let at = vec4<f32>(p, 1.0);
    var moved = vec3<f32>(0.0);
    for (var j = 0u; j < 4u; j++) {
        let b = u32(v.joints[j]) * 3u;
        moved += vec3<f32>(dot(bones.m[b], at), dot(bones.m[b + 1u], at), dot(bones.m[b + 2u], at)) * v.weights[j];
    }
    let lift = pieces.lift.xyz * moved.z;
    let ndc = (moved.xy + lift.xy) / max(1.0 + lift.z, 0.05) / (pieces.box_size.xy * 0.5) + vec2<f32>(pieces.lift.w, pieces.box_size.w);
    let depth = clamp(0.5 - moved.z * pieces.box_size.z - f32(v.order) * ORDER, 0.0, 1.0);
    return Out(vec4<f32>(ndc, depth, 1.0), v.uv, pieces.data[k + 5u]);
}

@fragment
fn fs_skin(in: Out) -> @location(0) vec4<f32> {
    let c = tap(picture, in.uv) * in.color;
    if c.a < 0.001 {
        discard;
    }
    return shade(c);
}

@fragment
fn fs_solid(in: Out) -> Solid {
    let c = tap(picture, in.uv) * in.color;
    if c.a < 0.001 {
        discard;
    }
    if c.a < 0.999 {
        return Solid(vec4<f32>(0.0), 1.0);
    }
    return Solid(shade(vec4<f32>(c.rgb, 1.0)), in.position.z);
}

@fragment
fn fs_edge(in: Out) -> @location(0) vec4<f32> {
    let c = tap(picture, in.uv) * in.color;
    if c.a < 0.001 || c.a >= 0.999 {
        discard;
    }
    return shade(c);
}

struct Two { @location(0) a: vec4<f32>, @location(1) b: vec4<f32> };
struct Three { @location(0) a: vec4<f32>, @location(1) b: vec4<f32>, @location(2) c: vec4<f32> };
struct Four { @location(0) a: vec4<f32>, @location(1) b: vec4<f32>, @location(2) c: vec4<f32>, @location(3) d: vec4<f32> };

fn painted(t: texture_2d<f32>, in: Out) -> vec4<f32> {
    let c = tap(t, in.uv) * in.color;
    return select(shade(c), vec4<f32>(0.0), c.a < 0.001);
}

@fragment
fn fs_skins2(in: Out) -> Two {
    return Two(painted(picture, in), painted(picture1, in));
}

@fragment
fn fs_skins3(in: Out) -> Three {
    return Three(painted(picture, in), painted(picture1, in), painted(picture2, in));
}

@fragment
fn fs_skins4(in: Out) -> Four {
    return Four(painted(picture, in), painted(picture1, in), painted(picture2, in), painted(picture3, in));
}
