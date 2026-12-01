@fragment
fn fs_meter(in: VertexOut) -> @location(0) vec4<f32> {
    let v = clamp(0.5 * (table_at(0u, 1u) + table_at(0u, 13u)), 0.0, 1.0);
    let p = v * v * (3.0 - 2.0 * v);
    return vec4<f32>(p, p, p, 1.0);
}
