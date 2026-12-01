fn bloom_bright(c: vec4<f32>) -> vec4<f32> {
    let l = max(c.r, max(c.g, c.b));
    let t = param(0u).x;
    let k = max(t * param(3u).x, 1e-4);
    let soft = clamp(l - t + k, 0.0, 2.0 * k);
    let gain = max(soft * soft / (4.0 * k), l - t) / max(l, 1e-4);
    var g = c * max(gain, 0.0);
    let grey = dot(g.rgb, vec3<f32>(0.2989, 0.587, 0.114));
    g = vec4<f32>(max(mix(vec3<f32>(grey), g.rgb, param(5u).x), vec3<f32>(0.0)), g.a);
    let strength = param(1u).x;
    if param(6u).x > 0.5 && strength > 1e-6 {
        g = min(g * strength, vec4<f32>(param(7u).x)) / strength;
    }
    return g;
}

fn glow_radius() -> f32 {
    let screen = fx.info.w * fx.area.z / fx.texel.z;
    let r = param(2u).x;
    return select(r, r / max(screen, 1e-4), param(10u).x > 0.5);
}

fn glow_level() -> f32 {
    let l = floor((fx.info.z - 1.0) * 0.5);
    return select(1.0, 1.7320508 * exp2(l - 1.0), l > 0.0);
}

@fragment
fn fs_bloom_bright(in: VertexOut) -> @location(0) vec4<f32> {
    return bloom_bright(tap(in.uv));
}

@fragment
fn fs_bloom_lite(in: VertexOut) -> @location(0) vec4<f32> {
    let step = px(glow_radius() * 0.5);
    var sum = vec4<f32>(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let w = f32((2 - abs(x)) * (2 - abs(y)));
            sum += bloom_bright(tap(in.uv + vec2<f32>(f32(x), f32(y)) * step)) * w;
        }
    }
    return sum / 16.0;
}

fn glow_blur(t: texture_2d<f32>, uv: vec2<f32>, dir: vec2<f32>, radius: f32) -> vec4<f32> {
    let r = max(radius * fx.info.w, 0.0);
    if r < 0.5 {
        return sample(t, uv);
    }
    let size = dot(dir, vec2<f32>(textureDimensions(t)));
    let k = dot(dir, fx.texel.xy) * size;
    let sigma = max(r / 2.5, 0.5) * k;
    let reach = min(r * k, 128.0);
    let q = dot(uv, dir) * size - 0.5;
    let first = ceil(q - reach);
    let last = floor(q + reach);
    var sum = vec4<f32>(0.0);
    var total = 0.0;
    for (var i = 0u; i < 129u; i++) {
        let j = first + 2.0 * f32(i);
        if j > last {
            break;
        }
        let a = exp(-(j - q) * (j - q) / (2.0 * sigma * sigma));
        let b = select(0.0, exp(-(j + 1.0 - q) * (j + 1.0 - q) / (2.0 * sigma * sigma)), j + 1.0 <= last);
        let at = (j + 0.5 + b / (a + b)) / size;
        sum += sample(t, uv + dir * (at - dot(uv, dir))) * (a + b);
        total += a + b;
    }
    return sum / max(total, 1e-6);
}

@fragment
fn fs_bloom_h(in: VertexOut) -> @location(0) vec4<f32> {
    return glow_blur(input_tex, in.uv, vec2<f32>(1.0, 0.0), glow_radius() * glow_level());
}

@fragment
fn fs_bloom_v(in: VertexOut) -> @location(0) vec4<f32> {
    return glow_blur(input_tex, in.uv, vec2<f32>(0.0, 1.0), glow_radius() * glow_level());
}

@fragment
fn fs_bloom_combine(in: VertexOut) -> @location(0) vec4<f32> {
    return tap(in.uv) + sample(aux0, in.uv) * param(9u).x;
}

fn glow_sum(uv: vec2<f32>) -> vec4<f32> {
    return sample(aux0, uv) + sample(aux1, uv) * param(9u).x;
}

@fragment
fn fs_bloom_add(in: VertexOut) -> @location(0) vec4<f32> {
    let tint = from_linear(param(4u).rgb) * param(4u).a;
    return vec4<f32>(glow_sum(in.uv).rgb * tint * param(1u).x, 0.0);
}

@fragment
fn fs_bloom_mix(in: VertexOut) -> @location(0) vec4<f32> {
    let tint = from_linear(param(4u).rgb) * param(4u).a;
    return tap(in.uv) + glow_sum(in.uv) * vec4<f32>(tint, 1.0) * param(1u).x;
}
