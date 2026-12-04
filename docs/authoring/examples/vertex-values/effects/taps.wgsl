struct Taps {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) left: vec2<f32>,
    @location(2) right: vec2<f32>,
    @location(3) up: vec2<f32>,
    @location(4) down: vec2<f32>,
};

@vertex
fn vs_taps(@builtin(vertex_index) i: u32) -> Taps {
    let uv = grid_uv(i);
    let step = px(param(0u).x);
    let across = vec2<f32>(step.x, 0.0);
    let along = vec2<f32>(0.0, step.y);
    return Taps(grid_position(uv), uv, uv - across, uv + across, uv - along, uv + along);
}

@fragment
fn fs_taps(in: Taps) -> @location(0) vec4<f32> {
    let around = (tap(in.left) + tap(in.right) + tap(in.up) + tap(in.down)) * 0.25;
    return mix(tap(in.uv), around, param(1u).x * mask_at(in.uv));
}
