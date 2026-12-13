use super::*;

#[test]
fn every_field_of_the_full_scene_parses_validates_and_names_its_feature() {
    let scene = full();
    assert_eq!(scene.features().into_iter().collect::<Vec<_>>(), EXPECTED);
    let Kind::Text(title) = &scene.layer("title").unwrap().kind else { panic!("title is no text") };
    assert!(title.laid_out() && title.styled() && title.fallback == ["sans", "serif"]);
    let Kind::Light(lamp) = &scene.layer("lamp").unwrap().kind else { panic!("lamp is no light") };
    assert_eq!(
        (lamp.light, lamp.cone, lamp.volumetric.map(|v| v.samples)),
        (Beam::Spot, [20.0, 40.0], Some(16))
    );
    let Kind::Sound(music) = &scene.layer("music").unwrap().kind else { panic!("music is no sound") };
    assert_eq!(music.clips().collect::<Vec<_>>(), ["theme", "wind"]);
    assert_eq!((music.mode, music.pause, music.stream), (Order::Random, Some([2.0, 8.0]), true));
    assert_eq!(scene.layer("sky").unwrap().blend, Blend::LinearBurn);
    assert!(Blend::LinearBurn.needs_feature() && !Blend::Luminosity.needs_feature() && BLENDS.len() == 34);
    assert_eq!(scene.layer("sky").unwrap().parallax, Parallax(Value::Fixed(Vec2([0.1, 0.02]))));
    assert_eq!(scene.assets["run"].cells(), 8);
    assert!(
        scene.assets["cat"].moves() && scene.assets["sky"].sampled() && scene.assets["serif"].collection()
    );
    assert_eq!(scene.timelines[0].events, [Event { t: 2.0, name: "drop".into() }]);
    assert!(scene.paths().contains("effects/ripple.wgsl") && scene.paths().contains("effects/ripple.json"));
    assert!(needs(&scene).cursor && needs(&scene).audio);
}

#[test]
fn the_full_scene_round_trips_and_the_sample_uses_none_of_its_features() {
    let scene = full();
    let text = scene.to_json().unwrap();
    let again = Scene::from_json(&reiwand_fill::whole(&text)).unwrap();
    assert_eq!(again, scene);
    assert_eq!(again.features(), scene.features());
    let written: Json = serde_json::from_str(&text).unwrap();
    assert_eq!(written["layers"][0]["parallax"], json!([0.1, 0.02]));
    assert_eq!(written["layers"][9]["opacity"]["keys"][0][2], json!({ "out": [0.5, 1.0] }));
    assert!(written["canvas"].get("clear").is_some() && written["layers"][7].get("redraw").is_some());
    let sample = Scene::from_json(&reiwand_fill::whole(SAMPLE)).unwrap();
    assert_eq!(sample.features(), ["particles"].into());
    let plain: Json = serde_json::from_str(&sample.to_json().unwrap()).unwrap();
    assert_eq!(plain["canvas"]["clear"], json!(true));
    assert!(plain["effects"] == json!({}), "{}", plain["effects"]);
    let even = json!({ "schema": SCHEMA, "canvas": { "size": [8, 8] },
        "layers": [{ "id": "a", "type": "solid", "color": "#000000", "parallax": [0.4, 0.4] }] });
    let even = Scene::from_json(&reiwand_fill::whole(&even.to_string())).unwrap();
    assert!(even.features().is_empty() && even.to_json().unwrap().to_string().contains("0.4"));
}

#[test]
fn clock_texts_keep_their_letters_and_date_texts_name_their_feature() {
    let text = |t: Json| {
        json!({ "schema": SCHEMA, "canvas": { "size": [100, 50] }, "layers": [{ "id": "t", "type": "text", "text": t }] })
            .to_string()
    };
    let scene =
        Scene::load(&reiwand_fill::whole(&text(json!({ "clock": "HH:mm Sydney" }))), &BTreeMap::new())
            .unwrap();
    assert!(scene.features().is_empty());
    let mut rt = Runtime::new(std::sync::Arc::new(scene), Values::new());
    rt.set_wall(13.0 * 3600.0 + 5.0 * 60.0);
    let frame = rt.frame([0.0, 0.0, 100.0, 50.0], Quality::Q3);
    assert!(matches!(&frame.draws[0].content, Content::Text { text, .. } if text == "13:05 Sydney"));
    let dated =
        Scene::load(&reiwand_fill::whole(&text(json!({ "date": "d MMMM yyyy" }))), &BTreeMap::new()).unwrap();
    assert!(dated.features().contains("clock_dates"));
    let wrong = json!({ "schema": SCHEMA, "canvas": { "size": [100, 50] },
        "layers": [{ "id": "s", "type": "solid", "color": "#000000", "opacity": { "date": "d" } }] });
    assert!(Scene::load(&reiwand_fill::whole(&wrong.to_string()), &BTreeMap::new()).is_err());
}

#[test]
fn video_lengths_come_from_their_headers() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
    for name in ["magenta-64x32.webm", "quadrants-64x32.webm"] {
        let bytes = std::fs::read(dir.join(name)).unwrap();
        let seconds = reiwand_scene::film_seconds(&bytes, &[]).unwrap();
        assert!(seconds > 0.0 && seconds < 60.0, "{name}: {seconds}");
    }
    let mut mp4 = vec![0, 0, 0, 108];
    mp4.extend(b"mvhd");
    mp4.extend([0; 12]);
    mp4.extend(1000u32.to_be_bytes());
    mp4.extend(2500u32.to_be_bytes());
    assert_eq!(reiwand_scene::film_seconds(b"junk", &mp4), Some(2.5));
    assert_eq!(reiwand_scene::film_seconds(b"junk", b"more junk"), None);
}

#[test]
fn anisotropy_is_refused_out_of_range_and_where_the_card_cannot_filter_with_it() {
    let load = |asset: Json| {
        let doc = json!({ "schema": SCHEMA, "canvas": { "size": [8, 8] }, "assets": { "pic": asset },
            "layers": [{ "id": "a", "type": "image", "image": "pic", "size": [8, 8] }] });
        Scene::load(&reiwand_fill::whole(&doc.to_string()), &BTreeMap::new()).map_err(|e| e.to_string())
    };
    let scene = load(json!({ "path": "p.png", "anisotropy": 16 })).unwrap();
    assert!(scene.assets["pic"].sampled() && scene.features().contains("texture_options"));
    for wrong in [
        json!({ "anisotropy": 17 }),
        json!({ "anisotropy": 0 }),
        json!({ "anisotropy": 8, "filter": "nearest" }),
        json!({ "anisotropy": 8, "wrap": "repeat" }),
        json!({ "anisotropy": 8, "atlas": [2, 2] }),
    ] {
        let mut asset = wrong.clone();
        asset["path"] = json!("p.png");
        let refused = load(asset).unwrap_err();
        assert!(refused.contains("/assets/pic/anisotropy"), "{wrong}: {refused}");
    }
}
