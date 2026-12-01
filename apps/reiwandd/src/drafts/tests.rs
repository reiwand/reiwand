#[test]
fn a_preview_on_a_real_screen_reports_its_console_and_a_plain_screen_does_not() {
    let said = crate::compositor::OutputStatus {
        console: vec!["log main.js: hello".into()],
        error: Some("main.js: boom (main.js line 3)".into()),
        ..Default::default()
    };
    let status: std::collections::BTreeMap<_, _> =
        [("DP-1".to_owned(), said.clone()), ("DP-2".to_owned(), said)].into();
    let shown = super::previews(&status, |name| name == "DP-1");
    assert_eq!(shown.keys().collect::<Vec<_>>(), ["DP-1"]);
    assert_eq!(shown["DP-1"].console, ["log main.js: hello"]);
    assert!(super::previews(&status, |_| false).is_empty());
}

#[test]
fn previews_left_in_the_settings_are_forgotten_and_screens_kept() {
    let mut config = reiwand_core::Config::default();
    for name in ["preview:page-lights", "preview:1", "DP-1"] {
        config.outputs.insert(name.into(), Default::default());
    }
    assert!(super::forget_previews(&mut config));
    assert_eq!(config.outputs.keys().collect::<Vec<_>>(), ["DP-1"]);
    assert!(!super::forget_previews(&mut config), "nothing left to forget was reported");
}

#[test]
fn previews_stay_in_memory_but_never_reach_the_saved_settings() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    let mut config = reiwand_core::Config::default();
    for name in ["preview:page-lights", "DP-1"] {
        config.outputs.insert(name.into(), Default::default());
    }
    super::save_config(&config, &path).unwrap();
    assert_eq!(config.outputs.len(), 2, "the settings in memory lost the preview");
    let saved = reiwand_core::Config::load(&path).unwrap();
    assert_eq!(saved.outputs.keys().collect::<Vec<_>>(), ["DP-1"]);
}

#[test]
fn a_preview_that_leaves_an_effect_out_reports_it() {
    let left = crate::compositor::OutputStatus {
        left_out: vec!["the effect haze was left out: it is too slow for this graphics card".into()],
        ..Default::default()
    };
    let status: std::collections::BTreeMap<_, _> = [("preview:7-0".to_owned(), left)].into();
    let shown = super::previews(&status, |_| false);
    assert_eq!(
        shown.get("preview:7-0").map(|s| &s.left_out[..]),
        Some(&["the effect haze was left out: it is too slow for this graphics card".to_owned()][..])
    );
}

#[test]
fn a_draft_reads_the_effects_of_its_folder() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/authoring/examples/own-effect");
    let read = |name: &str| -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(dir.join(name)).unwrap()).unwrap()
    };
    let doc = serde_json::json!({ "manifest": read("manifest.json"), "scene": read("scene.json") });
    let manifest = serde_json::from_value(doc["manifest"].clone()).unwrap();
    let scene = super::pack::draft_scene(&dir.canonicalize().unwrap(), &doc, &manifest).unwrap();
    assert!(
        scene.shader("duotone").is_some() && scene.shader("haze").is_some(),
        "the own effects are not read"
    );
}

#[test]
fn previews_draw_scenes_at_the_highest_level_whatever_the_screens_choose() {
    use reiwand_core::{Config, QualityChoice};
    let mut config = Config::default();
    config.set_option("playback.quality", "q0").unwrap();
    config.set_option("playback.quality.DP-1", "q1").unwrap();
    assert_eq!(super::scene_quality(&config, "preview:42-g0"), Some(QualityChoice::Fixed(3)));
    assert_eq!(super::scene_quality(&config, "DP-1"), Some(QualityChoice::Fixed(1)));
    assert_eq!(super::scene_quality(&config, "HDMI-A-1"), None, "a screen without its own level follows q0");
}
