fn electric_field(p: vec2<f32>, laps: f32, cells: array<vec2<i32>, 3>) -> f32 {
    var each = cells;
    var sum = 0.0;
    var amp = 0.5;
    var q = p;
    var span = DRIFT_SEEDED;
    for (var i = 0u; i < 3u; i++) {
        let by = vec2<f32>((i32(laps) * each[i]) % vec2<i32>(i32(span)));
        sum += amp * drift_gradient(q, vec4<f32>(by, 0.0, 0.0), span);
        q = mat2x2<f32>(1.6, 1.2, -1.2, 1.6) * q + 17.3;
        amp *= 0.5;
        span *= 2.0;
    }
    return sum;
}

fn color_electric(color: vec4<f32>, uv: vec2<f32>) -> vec4<f32> {
    let l = layer_uv(uv);
    let span = layer_extent();
    let p = vec2<f32>(l.x * span.x / max(span.y, 1.0), l.y) * param(3u).x * 4.0 + frame.seed;
    let laps = param(5u).y;
    let t = param(5u).z;
    let one = array<vec2<i32>, 3>(vec2<i32>(175, -100), vec2<i32>(400, 50), vec2<i32>(580, 560));
    let two = array<vec2<i32>, 3>(vec2<i32>(-125, 200), vec2<i32>(-440, 170), vec2<i32>(-908, -256));
    let a = electric_field(p + vec2<f32>(t * 0.7, -t * 0.4), laps, one);
    let b = electric_field(p * 1.3 + vec2<f32>(-t * 0.5, t * 0.8) + 7.7, laps, two);
    let near = 1.0 - min(abs(a - b) * 4.0, 1.0);
    let sharp = pow(near, mix(24.0, 2.0, param(4u).x));
    let line = smoothstep(param(2u).x, max(param(2u).y, param(2u).x + 1e-3), sharp);
    let tone = mix(from_linear(param(0u).rgb), from_linear(param(1u).rgb), line) * param(6u).x;
    let c = straight(color);
    let mode = u32(param(7u).x + 0.5);
    let k = line * mix(param(0u).a, param(1u).a, line) * mask_at(uv);
    let rgb = max(blend_mode(mode, c.rgb, tone, k), vec3<f32>(0.0));
    return vec4<f32>(rgb * c.a, c.a);
}
