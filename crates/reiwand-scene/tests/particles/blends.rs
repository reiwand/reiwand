use super::*;

fn blended(blend: &str) -> Vec<Issue> {
    issues(with(sparks(), json!({ "render": { "blend": blend } })))
}

fn refused(blend: &str) -> String {
    let text = scene(with(sparks(), json!({ "render": { "blend": blend } })), true);
    Scene::from_json(&reiwand_fill::whole(&text)).unwrap_err().to_string()
}

#[test]
fn a_system_blends_with_its_layer_or_in_place_with_the_modes_drawn_in_one_step() {
    for ok in ["layer", "normal", "add", "multiply", "screen", "exclusion"] {
        assert!(blended(ok).is_empty(), "{ok}: {:?}", blended(ok));
    }
}

#[test]
fn a_system_blend_that_reads_the_picture_below_is_refused_with_its_path() {
    for bad in ["overlay", "difference", "color_dodge", "luminosity", "none", ""] {
        let said = refused(bad);
        assert!(said.contains("blend"), "{bad}: {said}");
    }
}

#[test]
fn a_system_that_refracts_cannot_also_blend_on_its_own() {
    let refract = json!({ "normal": "wall", "units": "size", "amount": 0.4, "color": "none" });
    for blend in ["add", "normal"] {
        let found = issues(with(sparks(), json!({ "render": { "blend": blend, "refract": refract } })));
        assert!(
            found.iter().any(|i| matches!(i, Issue::Type(p) if p.ends_with("render/blend"))),
            "{blend}: {found:?}"
        );
    }
    let layer = issues(with(sparks(), json!({ "render": { "blend": "layer", "refract": refract } })));
    assert!(!layer.iter().any(|i| matches!(i, Issue::Type(p) if p.ends_with("render/blend"))), "{layer:?}");
}

#[test]
fn the_blend_of_a_system_is_always_written() {
    let text = scene(with(sparks(), json!({})), true);
    let mut doc: serde_json::Value = serde_json::from_str(&reiwand_fill::whole(&text)).unwrap();
    let at = |doc: &mut serde_json::Value| {
        doc["particles"].as_object_mut().unwrap().values_mut().next().unwrap()["render"].take()
    };
    let mut render = at(&mut doc);
    assert_eq!(render["blend"], "layer");
    let put = |doc: &mut serde_json::Value, render: &serde_json::Value| {
        doc["particles"].as_object_mut().unwrap().values_mut().next().unwrap()["render"] = render.clone();
    };
    render.as_object_mut().unwrap().remove("blend");
    put(&mut doc, &render);
    let said = Scene::from_json(&doc.to_string()).unwrap_err().to_string();
    assert!(said.contains("blend") && said.contains("is missing"), "{said}");
    render["blend"] = serde_json::Value::Null;
    put(&mut doc, &render);
    assert!(Scene::from_json(&doc.to_string()).is_err());
}
