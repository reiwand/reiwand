use super::*;

fn field((k, t): (usize, &&str)) -> String {
    let (attr, ty) = t.rsplit_once(' ').unwrap_or(("", t));
    format!("    @location({}) {attr} c{}: {ty},\n", k + 1, k + 1)
}

fn shader(given: &[&str], read: &[&str]) -> String {
    let fields = |list: &[&str]| list.iter().enumerate().map(field).collect::<String>();
    let value = |t: &&str| format!(", {}(1)", t.rsplit_once(' ').map_or(*t, |(_, ty)| ty));
    let values = given.iter().map(value).collect::<String>();
    format!(
        "struct Taps {{\n    @builtin(position) position: vec4<f32>,\n    @location(0) uv: vec2<f32>,\n{}}};\n\
         struct Reads {{\n    @location(0) uv: vec2<f32>,\n{}}};\n\
         @vertex\nfn vs_taps(@builtin(vertex_index) i: u32) -> Taps {{\n    let uv = grid_uv(i);\n    return Taps(grid_position(uv), uv{values});\n}}\n\
         @fragment\nfn fs_taps(in: Reads) -> @location(0) vec4<f32> {{\n    return tap(in.uv);\n}}\n",
        fields(given),
        fields(read)
    )
}

fn loaded(vertex: bool, wgsl: &str) -> Result<Descriptor, String> {
    let pass = match vertex {
        true => json!({ "entry": "fs_taps", "vertex": "vs_taps", "grid": [1, 1], "inputs": ["input"] }),
        false => json!({ "entry": "fs_taps", "inputs": ["input"] }),
    };
    packaged(
        |d| {
            d["passes"] = json!([pass]);
            d["options"] = json!([]);
            d["targets"] = json!({});
            d["cost"] = json!({ "taps": 1, "passes": 1, "scale": 1 });
        },
        wgsl,
    )
}

fn checked(vertex: bool, given: &[&str], read: &[&str]) -> Result<Descriptor, String> {
    loaded(vertex, &shader(given, read))
}

#[test]
fn a_vertex_entry_carries_numbers_and_vectors_up_to_location_fourteen() {
    let fourteen = ["vec2<f32>"; 14];
    checked(true, &fourteen, &fourteen).unwrap_or_else(|e| panic!("{e}"));
    checked(true, &fourteen, &fourteen[..3]).unwrap_or_else(|e| panic!("{e}"));
    checked(false, &[], &[]).unwrap_or_else(|e| panic!("{e}"));
    let kinds = [
        "f32",
        "vec3<f32>",
        "vec4<f32>",
        "@interpolate(flat) f32",
        "@interpolate(linear) vec2<f32>",
        "@interpolate(flat) u32",
        "@interpolate(flat) vec2<i32>",
    ];
    checked(true, &kinds, &kinds).unwrap_or_else(|e| panic!("{e}"));
    let gap = shader(&["vec2<f32>"; 2], &[]).replace("@location(1)  c1: vec2<f32>,\n", "");
    let gap = gap.replace("uv, vec2<f32>(1), vec2<f32>(1)", "uv, vec2<f32>(1)");
    assert!(gap.contains("@location(2)") && !gap.contains("@location(1)"), "{gap}");
    loaded(true, &gap).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn a_pixel_entry_that_reads_a_value_no_vertex_entry_gives_is_refused() {
    let pair = ["vec2<f32>"];
    let cases = [
        (
            checked(false, &pair, &pair),
            "pixel entry fs_taps of pass 0 reads location 1, but the pass has no vertex entry",
        ),
        (
            checked(true, &pair, &["vec2<f32>"; 2]),
            "reads location 2, but its vertex entry vs_taps gives locations 0 to 1",
        ),
        (checked(true, &pair, &["vec3<f32>"]), "reads location 1 with another type or interpolation"),
        (
            checked(true, &pair, &["@interpolate(flat) vec2<f32>"]),
            "reads location 1 with another type or interpolation",
        ),
    ];
    for (fault, wanted) in cases {
        let fault = fault.err().unwrap_or_default();
        assert!(fault.contains(wanted), "{fault}");
    }
}

#[test]
fn a_vertex_entry_gives_no_location_past_fourteen() {
    let fault = checked(true, &["vec2<f32>"; 15], &[]).err().unwrap_or_default();
    assert!(fault.contains("gives location 15; locations go from 0 to 14"), "{fault}");
}
