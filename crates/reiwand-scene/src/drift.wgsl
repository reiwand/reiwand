const DRIFT_NEAR: f32 = 32768.0;
const DRIFT_SEEDED: f32 = 262144.0;
const DRIFT_WIDE: f32 = 1048576.0;

fn drift_wrap(c: vec4<f32>, span: f32) -> vec4<f32> {
    return c - span * floor(c / span + 0.5);
}

fn drift_line(x: f32, by: vec2<f32>, span: f32) -> f32 {
    let i = floor(x + by.y);
    let f = fract(x + by.y);
    let c = drift_wrap(vec4<f32>(i, i + 1.0, 0.0, 0.0) + by.xxxx, span);
    return mix(hash(vec2<f32>(c.x, 0.0)), hash(vec2<f32>(c.y, 0.0)), f * f * (3.0 - 2.0 * f));
}

fn drift_value(p: vec2<f32>, by: vec4<f32>, span: f32) -> f32 {
    let i = floor(p + by.zw);
    let f = fract(p + by.zw);
    let c = drift_wrap(vec4<f32>(i, i + 1.0) + by.xyxy, span);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(c.xy), hash(c.zy), u.x), mix(hash(c.xw), hash(c.zw), u.x), u.y);
}

fn drift_gradient(p: vec2<f32>, by: vec4<f32>, span: f32) -> f32 {
    let i = floor(p + by.zw);
    let f = fract(p + by.zw);
    let c = drift_wrap(vec4<f32>(i, i + 1.0) + by.xyxy, span);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let a = mix(dot(hash2(c.xy) * 2.0 - 1.0, f), dot(hash2(c.zy) * 2.0 - 1.0, f - vec2<f32>(1.0, 0.0)), u.x);
    let b = mix(dot(hash2(c.xw) * 2.0 - 1.0, f - vec2<f32>(0.0, 1.0)), dot(hash2(c.zw) * 2.0 - 1.0, f - vec2<f32>(1.0)), u.x);
    return mix(a, b, u.y) * 1.4142;
}

fn drift_fbm(p: vec2<f32>, octaves: i32, first: u32, span: f32) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var q = p;
    var s = span;
    for (var i = 0; i < min(octaves, 8); i++) {
        sum += amp * drift_gradient(q, param(first + u32(i)), s);
        q = mat2x2<f32>(1.6, 1.2, -1.2, 1.6) * q + 17.3;
        amp *= 0.5;
        s *= 2.0;
    }
    return sum;
}
