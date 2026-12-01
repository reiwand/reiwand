const OUTSIDE_UV: vec2<f32> = vec2<f32>(-65536.0, -65536.0);

fn outside_layer(uv: vec2<f32>) -> vec2<f32> {
    let l = layer_uv(uv);
    return select(OUTSIDE_UV, uv, all(l >= vec2<f32>(0.0)) && all(l <= vec2<f32>(1.0)));
}

fn layer_extent() -> vec2<f32> {
    let o = from_layer(vec2<f32>(0.0));
    let unit = px(1.0);
    return vec2<f32>(length((from_layer(vec2<f32>(1.0, 0.0)) - o) / unit), length((from_layer(vec2<f32>(0.0, 1.0)) - o) / unit));
}

fn time_phase(t: texture_2d<f32>, uv: vec2<f32>) -> f32 {
    let p = asset_at(t, uv);
    return p.r * p.a;
}

fn gauss(t: texture_2d<f32>, uv: vec2<f32>, dir: vec2<f32>, radius: f32) -> vec4<f32> {
    let r = max(radius * fx.info.w, 0.0);
    if r < 0.5 {
        return sample(t, uv);
    }
    let dims = vec2<f32>(textureDimensions(t));
    let size = dot(dir, dims);
    let k = dot(dir, fx.texel.xy) * size;
    let sigma = max(r / 2.5, 0.5) * k;
    let h = 0.5 / (sigma * sigma);
    let reach = min(r * k, 128.0);
    let q = dot(uv, dir) * size - 0.5;
    let first = ceil(q - reach - 1e-3);
    let last = floor(q + reach + 1e-3);
    let lo = fx.clip.xy + 0.5 / dims;
    let hi = max(fx.clip.zw - 0.5 / dims, lo);
    let side = uv - dir * dot(uv, dir);
    let s = 2.0 * ceil((last - first + 1.0) / 130.0);
    var sum = vec4<f32>(0.0);
    var total = 0.0;
    for (var i = 0u; i < 65u; i++) {
        let j = first + s * f32(i);
        if j > last {
            break;
        }
        let a = exp(-(j - q) * (j - q) * h);
        let b = select(0.0, exp(-(j + 1.0 - q) * (j + 1.0 - q) * h), j + 1.0 <= last);
        let at = side + dir * (j + 0.5 + b / (a + b)) / size;
        sum += textureSampleLevel(t, samp, clamp(at, lo, hi), 0.0) * (a + b);
        total += a + b;
    }
    return sum / max(total, 1e-6);
}

