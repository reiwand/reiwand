fn wrapped(u: vec2<f32>) -> vec2<f32> {
    if item.shape.x > 2.5 {
        return 1.0 - abs(1.0 - (u - 2.0 * floor(u * 0.5)));
    }
    if item.shape.x > 1.5 {
        return fract(u);
    }
    return clamp(u, vec2<f32>(0.0), vec2<f32>(1.0));
}

fn picture_at(in: Out) -> vec2<f32> {
    if item.size.x > 0.5 {
        return item.uv.xy + fract(in.uv * item.shape.zw) * item.uv.zw;
    }
    let room = 0.5 / max(vec2<f32>(textureDimensions(src_tex)) * item.uv.zw, vec2<f32>(1.0));
    return item.uv.xy + clamp(wrapped(in.uv * item.shape.zw), room, 1.0 - room) * item.uv.zw;
}

fn round_tap(level: i32, at: vec2<f32>) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(src_tex, level));
    let lo = floor(item.uv.xy * size);
    let span = max(floor(item.uv.zw * size), vec2<f32>(1.0));
    let p = (at - item.uv.xy) * size - 0.5;
    let base = floor(p);
    let f = p - base;
    let a = lo + base - span * floor(base / span);
    let b = lo + (base + 1.0) - span * floor((base + 1.0) / span);
    let t00 = textureLoad(src_tex, vec2<i32>(vec2<f32>(a.x, a.y)), level);
    let t10 = textureLoad(src_tex, vec2<i32>(vec2<f32>(b.x, a.y)), level);
    let t01 = textureLoad(src_tex, vec2<i32>(vec2<f32>(a.x, b.y)), level);
    let t11 = textureLoad(src_tex, vec2<i32>(vec2<f32>(b.x, b.y)), level);
    return mix(mix(t00, t10, f.x), mix(t01, t11, f.x), f.y);
}

fn round_sample(at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(src_tex));
    let top = f32(textureNumLevels(src_tex) - 1u);
    let lod = clamp(log2(max(max(length(dx * size), length(dy * size)), 1e-8)), 0.0, top);
    let low = i32(floor(lod));
    let near = round_tap(low, at);
    if lod - floor(lod) < 1e-4 {
        return near;
    }
    return mix(near, round_tap(low + 1, at), lod - floor(lod));
}

@fragment
fn fs_picture(in: Out) -> @location(0) vec4<f32> {
    return finish(picture(in, picture_at(in)), in);
}

fn picture(in: Out, at: vec2<f32>) -> vec4<f32> {
    let tiles = in.uv * item.shape.zw;
    let dx = dpdx(tiles * item.uv.zw);
    let dy = dpdy(tiles * item.uv.zw);
    var t = textureSampleGrad(src_tex, samp, at, dx, dy);
    if item.size.y > 0.5 {
        t = textureSample(src_tex, samp, select(item.uv.xy + in.uv * item.uv.zw, at, item.size.y > 1.5));
    }
    if item.size.x > 0.5 {
        t = round_sample(at, dx, dy);
    }
    if item.shape.y > 0.5 {
        let size = vec2<f32>(textureDimensions(src_tex));
        t = textureLoad(src_tex, vec2<i32>(min(floor(at * size), size - 1.0)), 0);
    }
    return styled(t) * item.color;
}

@fragment
fn fs_kept(in: Out) -> @location(0) vec4<f32> {
    let room = 0.5 / vec2<f32>(textureDimensions(src_tex));
    let at = clamp(in.uv, item.quad.xy + room, item.quad.zw - room);
    return finish(styled(textureSample(src_tex, samp, at)) * item.color, in);
}

@fragment
fn fs_cut(in: Out) -> @location(0) vec4<f32> {
    if any(in.position.xy < item.grad.xy) || any(in.position.xy > item.grad.zw) {
        discard;
    }
    let size = vec2<f32>(textureDimensions(src_tex));
    let room = 0.5 / size;
    var at = clamp(in.uv, item.uv.xy + room, item.uv.zw - room);
    if item.shape.y > 0.5 {
        at = (floor(at * size) + 0.5) / size;
    }
    return finish(styled(textureSampleLevel(src_tex, samp, at, 0.0)) * item.color, in);
}

@fragment
fn fs_sheet(in: Out) -> @location(0) vec4<f32> {
    let at = item.uv.xy + in.uv * item.uv.zw;
    let t = textureSample(src_tex, samp, at);
    let given = textureSample(mask_tex, samp, at);
    let o = textureSampleLevel(back_tex, samp, in.uv * item.size.xy, 0.0);
    var rgb = select(vec3<f32>(0.0), t.rgb / t.a, t.a > 0.0001);
    if item.size.w > 0.5 {
        rgb = decode(rgb);
    }
    return select(vec4<f32>(rgb, t.a), o, item.size.z > 0.5 && all(t == given));
}
