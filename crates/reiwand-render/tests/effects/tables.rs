use super::*;

const METER: &str = "@fragment fn fs_meter(in: VertexOut) -> @location(0) vec4<f32> {
    return vec4<f32>(table_at(0u, 0u), table_at(0u, 1u), table_at(0u, 3u) / 4000000.0, 1.0);
}";

fn meter() -> Value {
    json!({ "id": "meter", "cost": {}, "params": [{ "id": "levels", "type": "table", "prefill": [0, 0, 0, 0] }],
        "passes": [{ "entry": "fs_meter", "inputs": ["previous", "asset:levels"] }] })
}

#[test]
fn a_table_reaches_the_shader_as_exact_numbers() {
    let set = Fx::new("meter", json!({ "levels": [0.25, 0.5, -3.0, 1_000_000.0] })).own(meter(), METER);
    let Some(shot) = set.shot() else { return };
    shot.check(&[((32, 16), [super::package::enc(0.25), super::package::enc(0.5), super::package::enc(0.25)])]);
    let Some(plain) = Fx::new("meter", json!({ "levels": [0, 0, 0, 0] })).own(meter(), METER).shot() else { return };
    plain.check(&[((32, 16), [0, 0, 0])]);
}

#[test]
fn a_table_a_script_changes_redraws_the_layer() {
    let Some(mut run) = Fx::new("meter", json!({ "levels": [0, 0, 0, 0] })).own(meter(), METER).run() else { return };
    run.shot().check(&[((32, 16), [0, 0, 0])]);
    let params = [("levels".to_string(), reiwand_scene::Param::Table(vec![0.25, 0.5, 0.0, 1_000_000.0]))].into();
    let control = reiwand_scene::EffectControl { at: 0, params, ..Default::default() };
    let effects = [("src".to_string(), vec![control])].into();
    run.runtime.set_script(reiwand_scene::ScriptOutputs { effects, ..Default::default() });
    let lit = [super::package::enc(0.25), super::package::enc(0.5), super::package::enc(0.25)];
    run.shot().check(&[((32, 16), lit)]);
}
