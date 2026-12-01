use super::*;
use crate::stage::report;
use reiwand_core::QualityChoice;

fn warned() -> (String, Option<[f32; 2]>) {
    let shown = report::wallpaper();
    let over = shown["over"].as_array().map(|o| [0, 1].map(|i| o[i].as_f64().unwrap() as f32));
    (shown["auto"].as_str().unwrap().to_owned(), over)
}

fn slow() -> Option<[f64; 2]> {
    let shown = report::wallpaper();
    shown["slow"].as_array().map(|o| [0, 1].map(|i| o[i].as_f64().unwrap()))
}

fn tier() -> String {
    report::wallpaper()["tier"].as_str().unwrap().to_owned()
}

fn heavy() -> (String, std::path::PathBuf) {
    let source = tempfile::tempdir().unwrap();
    let blur = |i: usize| json!({ "blend_space": "canvas", "id": format!("b{i}"), "type": "adjustment", "effects": [{ "effect": "blur", "params": { "radius": 30 } }] });
    let fade = json!({ "blend_space": "canvas", "id": "fade", "type": "solid", "color": "#ffffff",
        "opacity": { "timeline": "fade", "keys": [[0, 0], [1, 1]] } });
    let layers: Vec<_> = std::iter::once(fade).chain((0..120).map(blur)).collect();
    let mut text = json!({ "schema": reiwand_scene::SCHEMA, "canvas": { "size": [960, 540], "background": "#203040" },
        "clock": { "poster_time": 0.5 }, "layers": layers,
        "timelines": [{ "id": "fade", "duration": 1.0, "loop": "repeat" }] });
    reiwand_fill::complete(reiwand_fill::Format::Scene, &mut text);
    fs::write(source.path().join("scene.json"), text.to_string()).unwrap();
    let mut manifest = json!({ "schema": reiwand_format::SCHEMA, "id": "org.example.heavy", "version": "1.0.0",
        "title": "Heavy", "license": "CC0-1.0", "kind": "scene", "entry": "scene.json",
        "content": { "rating": "general" }, "photosensitive": false, "origin": { "kind": "original" } });
    reiwand_fill::manifests::complete(&mut manifest);
    fs::write(source.path().join("manifest.json"), manifest.to_string()).unwrap();
    let built = source.path().join("heavy.wpak");
    reiwand_format::build(source.path(), &built, &reiwand_format::Limits::default()).unwrap();
    let uid = store::store(&mut File::open(&built).unwrap(), "heavy.wpak").unwrap().0;
    let path = library::with(|lib| Ok(lib.item(&uid)?.path)).unwrap();
    (uid, path)
}

fn stall(stage: &mut Stage) {
    let at = std::time::Instant::now();
    for k in 0..300u32 {
        let when = at + std::time::Duration::from_millis(u64::from(k) * 33);
        stage.guided().guide.feed(when, 100.0, 33.3, (reiwand_scene::Quality::Q0, false));
    }
}

pub(super) fn no_quality_mode_stops_heavy_scenes() {
    let (uid, path) = heavy();
    let power = power::Power {
        charging: false,
        saver: true,
        low: false,
        thermal: 0,
        headroom: 0.0,
        still: false,
        percent: -1,
    };
    let Some(r) = renderer() else {
        return assert_eq!(ask(json!({ "op": "remove", "uids": [uid] })), Value::Null);
    };
    let mut stage = Stage::new(uid.clone(), pack::load(&path).unwrap());
    let shoot = |stage: &mut Stage, n: i64| {
        let shot =
            stage.render(r, ((64, 32), n * 100_000_000, 30), (power, reiwand_scene::Tier::T0), &[], false);
        shot.unwrap().fps
    };
    assert!(shoot(&mut stage, 0) > 0, "automatic stopped a scene before measuring it");
    assert_eq!(warned(), ("".into(), None));
    let (mut n, mut fps) = (1, 0);
    while report::wallpaper()["frame_ms"].is_null() && n < 600 {
        (n, fps) = (n + 1, shoot(&mut stage, n));
    }
    let shown = report::wallpaper();
    assert!(shown["frame_ms"].as_f64().is_some_and(|ms| ms > 0.0), "no frame was measured: {shown}");
    assert!((shown["period_ms"].as_f64().unwrap() - 1000.0 / f64::from(fps)).abs() < 0.01, "{shown}");
    assert!(!matches!(shown["verdict"].as_str(), None | Some("")), "{shown}");
    stall(&mut stage);
    assert!(shoot(&mut stage, n) > 0, "automatic stopped a scene while it was in sight");
    assert_eq!(report::wallpaper()["verdict"], "lowest");
    stage.hide();
    assert!(shoot(&mut stage, n) > 0, "automatic stopped a scene measured far too slow at the lowest level");
    assert_eq!(warned(), ("".into(), None));
    assert_eq!(report::wallpaper()["reason"], "saver", "power saving was told as slow frames");
    for choice in ["q0", "q1"] {
        assert_eq!(settings::setting("playback.quality", Some(choice)).unwrap(), choice);
        assert_eq!(warned().0, "lower", "{choice} kept warning of the old choice before a frame");
        assert!(warned().1.is_some() || slow().is_some(), "{choice} hid its cost before a frame");
        assert!(shoot(&mut stage, n + 1) > 0, "{choice} kept the scene still");
        let estimated = warned().1.is_some_and(|[c, b]| c > b && b == reiwand_scene::Tier::T0.budget());
        assert!(estimated || slow().is_some_and(|[f, p]| f > p), "{choice} {:?} {:?}", warned(), slow());
        assert_eq!(warned().0, "lower", "{choice}");
    }
    assert_eq!(settings::setting("playback.quality", Some("q0")).unwrap(), "q0");
    shoot(&mut stage, n + 1);
    for (ms, told) in [(1.0, ""), (100.0, "lower")] {
        let at = std::time::Instant::now();
        for k in 0..64u64 {
            let when = at + std::time::Duration::from_millis(k * 40);
            stage.guided().guide.feed(when, ms, 41.7, (reiwand_scene::Quality::Q0, false));
        }
        shoot(&mut stage, n + 1);
        assert_eq!((warned(), slow().is_some()), ((told.into(), None), ms > 50.0), "measured {ms} ms");
    }
    assert_eq!(settings::setting("playback.quality", Some("auto")).unwrap(), "auto");
    assert_eq!(warned(), ("".into(), None), "automatic warned of a scene it plays");
    let mut preview = Stage::new(uid.clone(), pack::load(&path).unwrap());
    preview.reports = None;
    assert_eq!(settings::setting("playback.quality", Some("q0")).unwrap(), "q0");
    let at = ((64, 32), 0, 30);
    let before = report::wallpaper();
    assert!(preview.render(r, at, (power, reiwand_scene::Tier::T3), &[], false).unwrap().fps > 0);
    assert_eq!(report::wallpaper(), before, "a preview wrote the wallpaper's level or left-out effects");
    assert_eq!(before["tier"], "T0");
    let home = warned().1.map_or(slow().is_some(), |[_, b]| b == reiwand_scene::Tier::T0.budget());
    assert!(home, "a preview wrote the report: {:?}", warned());
    assert_eq!(settings::setting("playback.quality", Some("auto")).unwrap(), "auto");
    assert!(shoot(&mut stage, n + 2) > 0 && warned().0.is_empty(), "automatic stopped it while loaded");
    let mut next = Stage::new(uid.clone(), pack::load(&path).unwrap());
    assert!(shoot(&mut next, n + 3) > 0, "the next load did not measure the scene again");
    stall(&mut next);
    next.hide();
    assert!(shoot(&mut next, n + 3) > 0 && warned().0.is_empty(), "automatic stopped it on the next load");
    let flips = std::thread::spawn(|| {
        (0..2000).for_each(|i| power::choose([QualityChoice::Fixed(0), QualityChoice::Auto][i % 2]));
    });
    while !flips.is_finished() {
        let told = warned();
        assert!(matches!((told.0.as_str(), told.1), ("", None) | ("lower", Some(_))), "{told:?}");
    }
    flips.join().unwrap();
    power::choose(QualityChoice::Fixed(0));
    let mut lock = Stage::new(uid.clone(), pack::load(&path).unwrap());
    lock.reports = Some(1);
    lock.render(r, at, (power, reiwand_scene::Tier::T3), &[], false).unwrap();
    assert_eq!(tier(), "T3", "the lock screen was not reported");
    report::forget(1);
    assert_eq!(tier(), "T0", "the home scene was forgotten");
    assert_eq!(warned().0, "lower", "the home scene's warning went with the lock screen's");
    power::choose(QualityChoice::Auto);
    report::forget(report::HOME);
    let nothing = json!({ "tier": "", "quality": "", "reason": "", "left_out": [], "over": null, "slow": null, "auto": "",
        "frame_ms": null, "period_ms": null, "verdict": "", "fps": null });
    assert_eq!(report::wallpaper(), nothing, "an image kept a scene's warning");
    assert_eq!(ask(json!({ "op": "remove", "uids": [uid] })), Value::Null);
}
