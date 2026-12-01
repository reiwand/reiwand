use super::*;

fn shader(given: &[&str], read: &[&str]) -> String {
    let field = |(k, t): (usize, &&str)| format!("    @location({}) c{}: {t},\n", k + 1, k + 1);
    let fields = |list: &[&str]| list.iter().enumerate().map(field).collect::<String>();
    let values = given.iter().map(|t| format!(", {t}(0.5)")).collect::<String>();
    format!(
        "struct Taps {{\n    @builtin(position) position: vec4<f32>,\n    @location(0) uv: vec2<f32>,\n{}}};\n\
         struct Reads {{\n    @location(0) uv: vec2<f32>,\n{}}};\n\
         @vertex\nfn vs_taps(@builtin(vertex_index) i: u32) -> Taps {{\n    let uv = grid_uv(i);\n    return Taps(grid_position(uv), uv{values});\n}}\n\
         @fragment\nfn fs_taps(in: Reads) -> @location(0) vec4<f32> {{\n    return tap(in.uv);\n}}\n",
        fields(given),
        fields(read)
    )
}

fn checked(vertex: bool, given: &[&str], read: &[&str]) -> Result<Descriptor, String> {
    let wgsl = shader(given, read);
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
        &wgsl,
    )
}

#[test]
fn a_vertex_entry_carries_up_to_fourteen_values_that_its_pixel_entry_reads() {
    let fourteen = ["vec2<f32>"; 14];
    checked(true, &fourteen, &fourteen).unwrap_or_else(|e| panic!("{e}"));
    checked(true, &fourteen, &fourteen[..3]).unwrap_or_else(|e| panic!("{e}"));
    checked(false, &[], &[]).unwrap_or_else(|e| panic!("{e}"));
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
    ];
    for (fault, wanted) in cases {
        let fault = fault.err().unwrap_or_default();
        assert!(fault.contains(wanted), "{fault}");
    }
}

#[test]
fn a_vertex_entry_gives_two_component_values_after_uv_without_gaps_and_at_most_fourteen() {
    let cases = [
        (checked(true, &["vec2<f32>"; 15], &[]), "gives location 15; at most 14 values go besides uv"),
        (checked(true, &["vec3<f32>"], &[]), "needs location 1 as a vec2<f32>"),
    ];
    for (fault, wanted) in cases {
        let fault = fault.err().unwrap_or_default();
        assert!(fault.contains(wanted), "{fault}");
    }
    let gap = shader(&["vec2<f32>"; 2], &[]).replace("@location(1) c1: vec2<f32>,\n", "");
    let gap = gap.replace("uv, vec2<f32>(0.5), vec2<f32>(0.5)", "uv, vec2<f32>(0.5)");
    let fault = packaged(
        |d| {
            d["passes"] =
                json!([{ "entry": "fs_taps", "vertex": "vs_taps", "grid": [1, 1], "inputs": ["input"] }]);
            d["options"] = json!([]);
            d["targets"] = json!({});
        },
        &gap,
    );
    let fault = fault.err().unwrap_or_default();
    assert!(fault.contains("needs location 1 as a vec2<f32>"), "{fault}");
}
