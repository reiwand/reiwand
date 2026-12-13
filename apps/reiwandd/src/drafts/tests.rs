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

#[test]
fn a_draft_picture_past_the_room_of_the_shown_ones_is_read_when_it_is_shown() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.png");
    image::RgbaImage::from_pixel(6, 4, image::Rgba([9, 8, 7, 255])).save(&path).unwrap();
    assert!(super::waits::later(&path, false, 0, 8192).is_none(), "a picture that fits is read at once");
    let later = super::waits::later(&path, false, super::DECODED, 8192).expect("it waits");
    assert_eq!((later.size(), later.resident()), ((6, 4), false));
    assert_eq!(later.image().unwrap().get_pixel(5, 3).0, [9, 8, 7, 255]);
}

#[test]
fn an_animated_draft_picture_past_the_room_is_not_kept_decoded() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.gif");
    image::RgbaImage::from_pixel(6, 4, image::Rgba([9, 8, 7, 255])).save(&path).unwrap();
    let (fits, _) = super::waits::moving(&path, 0).unwrap();
    assert!(fits.resident() && fits.stays(), "one that fits is decoded and counted as always there");
    let (waits, durations) = super::waits::moving(&path, super::DECODED).unwrap();
    assert_eq!((waits.late(), waits.resident(), durations.len()), (true, false, 1));
    assert_eq!(waits.image().unwrap().dimensions(), waits.size());
}

#[test]
fn a_draft_picture_whose_header_claims_more_than_a_picture_may_be_does_not_wait() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.bmp");
    let mut bmp = vec![0u8; 54];
    bmp[..2].copy_from_slice(b"BM");
    (bmp[10], bmp[14], bmp[26], bmp[28]) = (54, 40, 1, 24);
    bmp[18..22].copy_from_slice(&40_000u32.to_le_bytes());
    bmp[22..26].copy_from_slice(&40_000u32.to_le_bytes());
    std::fs::write(&path, bmp).unwrap();
    assert_eq!(reiwand_render::image_size(&path).unwrap(), (40_000, 40_000));
    assert!(
        super::waits::later(&path, false, super::DECODED, 8192).is_none(),
        "it is read, and refused, at once"
    );
}

#[test]
fn a_draft_counts_what_stays_decoded_as_before_and_refuses_only_past_the_room() {
    let count = |image: &reiwand_render::Pixels, decoded: u64| {
        let (mut decoded, mut waiting) = (decoded, 0);
        (super::waits::count(image, (&mut decoded, &mut waiting)), decoded, waiting)
    };
    let plain = reiwand_render::Pixels::new(image::RgbaImage::new(2, 2));
    assert_eq!(count(&plain, super::DECODED - 16), (true, super::DECODED, 0), "it fits");
    assert!(!count(&plain, super::DECODED - 15).0, "a decoded copy past the room is refused");
    let level = vec![image::RgbaImage::new(1, 1)];
    let leveled = reiwand_render::Pixels::leveled(image::RgbaImage::new(2, 2), level);
    assert_eq!(count(&leveled, super::DECODED - 16), (true, super::DECODED, 0), "own levels are not counted");
    let waits = reiwand_render::Pixels::deferred((2, 2), || None);
    assert_eq!(count(&waits, super::DECODED), (true, super::DECODED, 16), "a waiting one holds nothing");
}

#[test]
fn a_draft_picture_that_is_decoded_smaller_than_its_file_does_not_wait() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.png");
    image::RgbaImage::new(64, 8).save(&path).unwrap();
    assert!(super::waits::later(&path, false, super::DECODED, 64).is_some(), "drawn whole: it may wait");
    assert!(
        super::waits::later(&path, false, super::DECODED, 32).is_none(),
        "shrunk on this card: counted as decoded"
    );
}
