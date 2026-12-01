use super::*;
use image::RgbaImage;
use std::path::Path;

#[test]
fn images_get_meta_color_and_thumbnails() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("wide.png");
    RgbaImage::from_pixel(600, 300, image::Rgba([0, 255, 0, 255])).save(&path).unwrap();
    let thumbs = vec![(256, dir.path().join("256.jpg")), (1024, dir.path().join("1024.jpg"))];
    let response = handle(&Request { path, kind: Kind::Image, thumbs, draw: 0 });
    assert_eq!(
        (response.meta.width, response.meta.height, response.meta.error),
        (Some(600), Some(300), None)
    );
    assert_eq!((response.written, response.failure), (vec![1024, 256], None));
    let small = image::open(dir.path().join("256.jpg")).unwrap();
    assert_eq!((small.width(), small.height()), (256, 128));
    assert_eq!(image::open(dir.path().join("1024.jpg")).unwrap().width(), 600);
    let missing =
        handle(&Request { path: dir.path().join("gone.png"), kind: Kind::Image, thumbs: vec![], draw: 0 });
    assert!(missing.missing && missing.meta.error.is_none());
    let junk = dir.path().join("junk.png");
    std::fs::write(&junk, b"not an image").unwrap();
    let junk = handle(&Request { path: junk, kind: Kind::Image, thumbs: vec![], draw: 0 });
    assert!(!junk.missing && junk.meta.error.is_some());
    let jpeg = dir.path().join("large.jpg");
    image::RgbImage::from_pixel(2400, 1200, image::Rgb([0, 255, 0])).save(&jpeg).unwrap();
    let thumbs = vec![(256, dir.path().join("j256.jpg"))];
    let large = handle(&Request { path: jpeg, kind: Kind::Image, thumbs, draw: 0 });
    assert_eq!((large.meta.width, large.meta.height, large.written), (Some(2400), Some(1200), vec![256]));
    let thumb = image::open(dir.path().join("j256.jpg")).unwrap();
    assert_eq!((thumb.width(), thumb.height()), (256, 128));
    for (frame, side) in [(0xc2, 60000u16), (0xc0, 30000)] {
        let mut bytes = std::fs::read(dir.path().join("j256.jpg")).unwrap();
        let at = bytes.windows(2).position(|m| m == [0xff, 0xc0]).unwrap();
        bytes[at + 1] = frame;
        bytes[at + 5..at + 9].copy_from_slice(&[side.to_be_bytes(), side.to_be_bytes()].concat());
        let huge = dir.path().join("huge.jpg");
        std::fs::write(&huge, bytes).unwrap();
        let start = std::time::Instant::now();
        let thumbs = vec![(256, dir.path().join("h.jpg"))];
        let huge = handle(&Request { path: huge, kind: Kind::Image, thumbs, draw: 0 });
        assert!(huge.meta.error.is_some() && huge.written.is_empty(), "a {side} px JPEG was decoded");
        assert!(start.elapsed() < std::time::Duration::from_secs(2), "{:?}", start.elapsed());
    }
}

const MAGENTA: &str = "../../tests/fixtures/magenta-64x32.webm";
const SCRATCH: &str = "REIWAND_TEST_SCRATCH";

fn package(dir: &Path, kind: &str, entry: &str, preview: Option<&str>) -> PathBuf {
    let source = dir.join(kind);
    std::fs::create_dir(&source).unwrap();
    RgbaImage::from_pixel(80, 40, image::Rgba([255, 0, 0, 255])).save(source.join("image.png")).unwrap();
    RgbaImage::from_pixel(20, 20, image::Rgba([0, 0, 255, 255])).save(source.join("preview.png")).unwrap();
    if kind == "video" {
        std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join(MAGENTA), source.join("clip.webm")).unwrap();
    }
    if kind == "scene" {
        let scene = r##"{"schema": "reiwand.scene/7", "canvas": {"size": [64, 32]}, "layers": [{ "blend_space": "canvas", "id": "fill", "type": "solid", "color": "#ff0000"}]}"##;
        std::fs::write(source.join("scene.json"), crate::whole::scene(scene)).unwrap();
    }
    let mut manifest = serde_json::json!({"schema": reiwand_format::SCHEMA, "id": "org.example.calm", "version": "1.0.0",
        "title": "Calm", "license": "CC0-1.0", "kind": kind, "entry": entry, "previews": {"thumbnail": preview},
        "content": {"rating": "general"}, "photosensitive": false, "origin": {"kind": "original"}});
    reiwand_fill::manifests::complete(&mut manifest);
    std::fs::write(source.join("manifest.json"), manifest.to_string()).unwrap();
    let wpak = dir.join(format!("{kind}.wpak"));
    reiwand_format::build(&source, &wpak, &reiwand_format::Limits::default()).unwrap();
    wpak
}

#[test]
fn packages_show_their_preview_and_entry() {
    let dir = tempfile::tempdir().unwrap();
    let wpak = package(dir.path(), "image", "image.png", Some("preview.png"));
    let thumbs = vec![(256, dir.path().join("thumb.jpg"))];
    let response = handle(&Request { path: wpak.clone(), kind: Kind::Package, thumbs, draw: 0 });
    assert_eq!(
        (response.meta.width, response.meta.height, response.meta.color),
        (Some(80), Some(40), Some(0xff))
    );
    assert_eq!(image::open(dir.path().join("thumb.jpg")).unwrap().width(), 20);
    let blob = dir.path().join("blobs").join("entry");
    assert!(!crate::apply::materialize(&wpak, &blob).unwrap());
    assert_eq!(
        ImageReader::open(&blob).unwrap().with_guessed_format().unwrap().decode().unwrap().width(),
        80
    );
    let scene = package(dir.path(), "scene", "scene.json", None);
    let thumbs = vec![(256, dir.path().join("drawn.jpg"))];
    let response = handle(&Request { path: scene.clone(), kind: Kind::Package, thumbs, draw: 0 });
    match response.failure {
        None => {
            let drawn = image::open(dir.path().join("drawn.jpg")).unwrap().into_rgb8();
            assert_eq!((drawn.width(), drawn.height(), response.meta.color), (64, 32, Some(0xff0000)));
            assert!(drawn.pixels().all(|p| p[0] > 240 && p[1] < 16 && p[2] < 16), "the scene is drawn");
        }
        Some(e) => assert!(std::env::var_os("REIWAND_REQUIRE_GPU").is_none(), "GPU required: {e}"),
    }
    assert!(crate::apply::materialize(&scene, &blob.with_file_name("scene")).is_err());
    std::fs::create_dir(dir.path().join("second")).unwrap();
    let shown = package(&dir.path().join("second"), "scene", "scene.json", Some("preview.png"));
    let thumbs = vec![(2048, dir.path().join("kept.jpg"))];
    let response = handle(&Request { path: shown.clone(), kind: Kind::Package, thumbs, draw: 0 });
    assert_eq!((response.meta.error, response.failure, response.meta.width), (None, None, Some(64)));
    assert_eq!(response.short, Some(20), "a preview smaller than the scene kept without drawing");
    let large = vec![(2048, dir.path().join("large.jpg"))];
    let drawn = handle(&Request { path: shown, kind: Kind::Package, thumbs: large, draw: 512 });
    let width = image::open(dir.path().join("large.jpg")).unwrap().width();
    let gpu = reiwand_render::Renderer::shared().is_ok();
    assert_eq!(drawn.undrawn.is_some(), !gpu, "a cover that cannot be drawn says why");
    assert_eq!(drawn.short, (!gpu).then_some(20), "a cover smaller than the scene says so");
    assert_eq!(
        width,
        if gpu { 64 } else { 20 },
        "a cover smaller than the size asked is drawn from the scene"
    );
}

mod table {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/features.rs"));
}

#[test]
fn packages_the_desktop_cannot_draw_keep_their_preview_and_say_why() {
    let dir = tempfile::tempdir().unwrap();
    let mut cases = table::cases();
    cases.push(("effects".into(), table::effects()));
    for (name, case) in &cases {
        let wpak = table::build(name, case, dir.path()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let facts = reiwand_format::open(&wpak, &reiwand_format::Limits::default()).unwrap().facts.features;
        let refused = reiwand_format::features::refused("desktop", &facts);
        let thumbs = vec![(256, dir.path().join(format!("{name}.jpg")))];
        let response = handle(&Request { path: wpak.clone(), kind: Kind::Package, thumbs, draw: 0 });
        let error = response.meta.error.unwrap_or_default();
        assert_eq!(response.written, [256], "{name}");
        let materialized = crate::apply::materialize(&wpak, &dir.path().join(format!("{name}.blob")));
        if refused.is_empty() {
            assert!(error.is_empty(), "{name}: {error}");
            let failed = materialized.err().map(|e| e.to_string()).unwrap_or_default();
            assert!(!failed.contains("needs a newer version"), "{name}: {failed}");
            continue;
        }
        assert!(error.starts_with("this package needs a newer version of Reiwand"), "{name}: {error}");
        for feature in &refused {
            let why = format!("{feature} ({})", reiwand_format::features::explain(feature));
            assert!(error.contains(&why), "{name}: {error}");
        }
        let refused = materialized.unwrap_err().to_string();
        assert!(refused.contains("needs a newer version"), "{refused}");
    }
}

#[test]
fn a_video_package_is_read_when_the_temporary_folder_cannot_be_written() {
    let Some(root) = std::env::var_os(SCRATCH).map(PathBuf::from) else {
        let dir = tempfile::tempdir().unwrap();
        let blocked = dir.path().join("read-only");
        std::fs::write(&blocked, b"").unwrap();
        let name = "worker::tests::a_video_package_is_read_when_the_temporary_folder_cannot_be_written";
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name, "--nocapture"])
            .env(SCRATCH, dir.path())
            .env("XDG_CACHE_HOME", dir.path().join("cache"))
            .env("TMPDIR", &blocked)
            .status()
            .unwrap();
        assert!(status.success());
        return;
    };
    let wpak = package(&root, "video", "clip.webm", None);
    let thumbs = vec![(256, root.join("video.jpg"))];
    let response = handle(&Request { path: wpak, kind: Kind::Package, thumbs, draw: 0 });
    assert_eq!((response.meta.error, response.meta.width, response.written), (None, Some(64), vec![256]));
    let scratch = root.join("cache").join("reiwand").join("scratch");
    let runs = std::fs::read_dir(scratch).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_dir());
    let left: Vec<_> = runs.flat_map(|run| std::fs::read_dir(run).unwrap()).collect();
    assert!(left.is_empty(), "the copy of the video is left behind: {left:?}");
}
