fn sample(t: texture_2d<f32>, uv: vec2<f32>) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(t));
    let half = 0.5 / size;
    let lo = fx.clip.xy + half;
    var at = clamp(uv, lo, max(fx.clip.zw - half, lo));
    let q = fx.view[2];
    let read = fx.view[1].w;
    if read > 1.5 && read < 2.5 {
        at = (floor(at * size) + 0.5) / size;
    } else if read > 0.5 {
        let ends = ceil(floor(q * size.xyxy * 256.0 + 0.5) / 256.0 - 0.5);
        let first = (ends.xy + 0.5) / size;
        let last = max((ends.zw - 0.5) / size, first);
        let slack = 0.002 / fx.area.zw;
        if all(uv >= q.xy - slack) && all(uv <= q.zw + slack) {
            at = clamp(at, first, last);
        } else if read < 1.5 {
            at = select(at, min(at, first - 2.0 * half), uv < q.xy);
            at = select(at, max(at, last + 2.0 * half), uv > q.zw);
        }
    }
    return textureSampleLevel(t, samp, at, 0.0);
}
