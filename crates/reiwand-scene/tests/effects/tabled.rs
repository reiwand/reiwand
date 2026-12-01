use super::*;

fn meter() -> &'static Descriptor {
    probe(
        json!({ "id": "probe_table", "params": [{ "id": "levels", "type": "table", "prefill": [0, 0, 0, 0] }],
            "passes": [{ "entry": "fs_a", "inputs": ["previous", "asset:levels"] }] }),
        "",
    )
}

fn found(levels: serde_json::Value) -> Vec<String> {
    meter();
    let text = json!({ "schema": SCHEMA, "canvas": { "size": [64, 32] }, "assets": { "a": { "path": "a.png" } },
        "layers": [{ "blend_space": "canvas", "id": "l", "type": "image", "filter_values": "light", "image": "a",
            "effects": [{ "effect": "probe_table", "params": { "levels": levels } }] }] });
    match Scene::from_json(&reiwand_fill::whole(&text.to_string())) {
        Ok(scene) => scene.validate(&BTreeMap::new()).iter().map(ToString::to_string).collect(),
        Err(e) => vec![e.to_string()],
    }
}

#[test]
fn a_table_holds_exactly_as_many_numbers_as_its_prefill() {
    assert_eq!(found(json!([0.5, -0.25, 0, 1])), Vec::<String>::new());
    for bad in [json!([0.5, 0, 1]), json!([0, 0, 0, 0, 0]), json!(3), json!("loud"), json!([0, 0, 0, "x"])] {
        assert!(found(bad.clone()).iter().any(|f| f.contains("levels")), "{bad}");
    }
    let keyed = json!({ "keys": [[0, [0, 0, 0, 0]], [2, [1, -1, 0.5, 0]]] });
    assert_eq!(found(keyed.clone()), Vec::<String>::new());
    assert!(found(json!({ "keys": [[0, [0, 0, 0, 0]], [2, [1, 1]]] })).iter().any(|f| f.contains("levels")));
    let mut runtime = runtime(json!([{ "effect": "probe_table", "params": { "levels": keyed } }]));
    runtime.advance(1.0);
    let frame = runtime.frame(VIEW, Quality::Q3);
    assert_eq!(frame.effects[0].tables, vec![("levels", vec![0.5, -0.5, 0.25, 0.0])]);
}

#[test]
fn scripts_set_a_table_of_the_same_size_and_others_are_dropped() {
    meter();
    let mut runtime = runtime(json!([{ "effect": "probe_table", "params": { "levels": [0, 0, 0, 0] } }]));
    let set = |list: Vec<f32>| {
        let params = [("levels".to_string(), Param::Table(list))].into();
        let effects = [("l".to_string(), vec![EffectControl { at: 0, params, ..Default::default() }])].into();
        ScriptOutputs { effects, ..Default::default() }
    };
    assert!(runtime.set_script(set(vec![0.1, 0.2, 0.3, 0.4])));
    assert_eq!(runtime.frame(VIEW, Quality::Q3).effects[0].tables[0].1, [0.1, 0.2, 0.3, 0.4]);
    runtime.advance(0.1);
    assert!(runtime.set_script(set(vec![0.5; 4])));
    assert_eq!(runtime.frame(VIEW, Quality::Q3).effects[0].tables[0].1, [0.5; 4]);
    runtime.set_script(set(vec![0.5; 7]));
    assert_eq!(runtime.frame(VIEW, Quality::Q3).effects[0].tables[0].1, [0.0; 4]);
    let slot = meter().params.iter().position(|p| p.id == "levels").unwrap();
    assert_eq!(runtime.frame(VIEW, Quality::Q3).effects[0].slots[slot], [4.0, 0.0, 0.0, 0.0]);
}
