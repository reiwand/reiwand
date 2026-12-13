fn sample(t: texture_2d<f32>, uv: vec2<f32>) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(t));
    let half = 0.5 / size;
    let lo = fx.clip.xy + half;
    var at = clamp(uv, lo, max(fx.clip.zw - half, lo));
    let q = fx.view[2];
    if fx.view[1].w > 1.5 {
        at = (floor(at * size) + 0.5) / size;
    } else if fx.view[1].w > 0.5 {
        if all(uv >= q.xy) && all(uv <= q.zw) {
            at = clamp(at, q.xy + half, max(q.zw - half, q.xy + half));
        } else {
            at = select(at, min(at, q.xy - half), uv < q.xy);
            at = select(at, max(at, q.zw + half), uv > q.zw);
        }
    }
    return textureSampleLevel(t, samp, at, 0.0);
}
