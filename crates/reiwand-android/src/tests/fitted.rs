use super::*;
use reiwand_core::Fit;

pub(super) fn a_scene_takes_the_fit_chosen_for_the_screen() {
    let source = tempfile::tempdir().unwrap();
    let mut text = json!({ "schema": reiwand_scene::SCHEMA, "canvas": { "size": [64, 32], "background": "#000000" },
        "layers": [{ "blend_space": "canvas", "id": "card", "type": "solid", "color": "#4060ff", "size": [64, 32] }] });
    reiwand_fill::complete(reiwand_fill::Format::Scene, &mut text);
    assert_eq!(text["canvas"]["fit"], "fill");
    fs::write(source.path().join("scene.json"), text.to_string()).unwrap();
    let mut manifest = json!({ "schema": reiwand_format::SCHEMA, "id": "org.example.fitted", "version": "1.0.0",
        "title": "Fitted", "license": "CC0-1.0", "kind": "scene", "entry": "scene.json",
        "content": { "rating": "general" }, "photosensitive": false, "origin": { "kind": "original" } });
    reiwand_fill::manifests::complete(&mut manifest);
    fs::write(source.path().join("manifest.json"), manifest.to_string()).unwrap();
    let built = source.path().join("fitted.wpak");
    reiwand_format::build(source.path(), &built, &reiwand_format::Limits::default()).unwrap();
    let uid = store::store(&mut File::open(&built).unwrap(), "fitted.wpak").unwrap().0;
    let path = library::with(|lib| Ok(lib.item(&uid)?.path)).unwrap();
    let power = power::Power {
        charging: true,
        saver: false,
        low: false,
        thermal: 0,
        headroom: 0.0,
        still: false,
        percent: -1,
    };
    let chosen = |fit: Option<Fit>| {
        settings::update(|config| {
            config.default.fit = fit;
            Ok(())
        })
        .unwrap()
    };
    if let Some(r) = renderer() {
        let mut stage = Stage::new(uid.clone(), pack::load(&path).unwrap());
        let mut shown = |fit: Option<Fit>| {
            chosen(fit);
            let shot =
                stage.render(r, ((32, 32), 0, 60), (power, reiwand_scene::Tier::T3), &[], true).unwrap();
            let (size, uv) = (shot.image.map(|i| i.size()), shot.uv.map(|(u, _)| (u.offset, u.scale)));
            (stage.rect, size, uv)
        };
        let filled = ([16.0, 0.0, 32.0, 32.0], Some((32, 32)), None);
        assert_eq!(shown(None), filled, "a scene without a chosen fit left its canvas fit");
        let (whole, size, uv) = shown(Some(Fit::Fit));
        assert_eq!(whole[2], 64.0, "the fit chosen for the screen did not reach the scene: {whole:?}");
        assert_eq!((size, uv), (Some((32, 16)), Some(([0.0, -0.5], [1.0, 2.0]))), "drawn past its canvas");
        assert_eq!(shown(Some(Fit::Fill)), filled);
    }
    chosen(None);
    assert_eq!(ask(json!({ "op": "remove", "uids": [uid] })), Value::Null);
}
