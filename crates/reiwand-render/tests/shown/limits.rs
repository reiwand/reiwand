use super::*;
use reiwand_render::Pixels;

pub fn huge(side: u32) -> Vec<u8> {
    let crc = |bytes: &[u8]| {
        let step = |c: u32, b: &u8| {
            (0..8).fold(c ^ u32::from(*b), |c, _| (c >> 1) ^ (0xedb8_8320 & (c & 1).wrapping_neg()))
        };
        !bytes.iter().fold(!0u32, step)
    };
    let chunk = |kind: &[u8; 4], data: &[u8]| {
        let body = [&kind[..], data].concat();
        [&(data.len() as u32).to_be_bytes()[..], &body, &crc(&body).to_be_bytes()].concat()
    };
    let header = [&side.to_be_bytes()[..], &side.to_be_bytes(), &[8, 6, 0, 0, 0]].concat();
    [&b"\x89PNG\r\n\x1a\n"[..], &chunk(b"IHDR", &header), &chunk(b"IDAT", &[]), &chunk(b"IEND", &[])].concat()
}

#[test]
fn a_header_that_claims_more_than_a_picture_may_be_is_refused_when_loading() {
    let scene = scene();
    for side in [40_000, i32::MAX as u32] {
        let read = |path: &str| Ok(if path == "a.png" { png(COLORS[0]) } else { huge(side) });
        assert!(SceneAssets::read(&scene, read).is_err(), "a side of {side} was taken to wait");
    }
    let mut pictures = Pictures::new(u64::MAX, reiwand_render::picture_limits());
    let mut assets = SceneAssets::default();
    let asset = &scene.assets["a"];
    let read = |_: &str| Ok(huge(16_000));
    assert!(
        pictures.add::<ImageError>((&mut assets, "a", asset), read, still).is_err(),
        "it fits: decoded at once"
    );
    assert_eq!(Pixels::deferred((u32::MAX, u32::MAX), || None).bytes(), u64::MAX, "sums cannot wrap");
}

#[test]
fn pictures_that_are_always_loaded_must_fit_or_the_scene_is_refused() {
    let mut doc: serde_json::Value = serde_json::to_value(scene()).unwrap();
    doc["particles"] = json!({ "dots": { "capacity": 2, "render": { "texture": "c" },
        "emitters": [{ "shape": { "point": [8, 8] }, "bursts": [{ "count": 1 }] }],
        "init": { "life": [10, 10], "speed": [0, 0], "size": [4, 4] } } });
    let dots = json!({ "id": "p", "type": "particles", "system": "dots" });
    doc["layers"].as_array_mut().unwrap().push(dots);
    let scene = Scene::from_json(&crate::gpu::whole(&doc.to_string())).unwrap();
    assert!(scene.picture_uses(|id| id == "c").always.contains("c"));
    assert!(!carried(&scene, 3 * 4096).overfull(&scene), "everything fits");
    assert!(!carried(&scene, 4096).overfull(&scene), "the picture of the particles fits by itself");
    assert!(carried(&scene, 4000).overfull(&scene), "the picture of the particles alone is too much");
}

#[test]
fn a_decoded_copy_that_cannot_leave_memory_counts_against_the_room() {
    let Some(r) = renderer() else { return };
    let scene = scene();
    let mut assets = carried(&scene, 2 * 4096);
    assets.images.insert("a".into(), Pixels::new(RgbaImage::new(SIDE, SIDE)));
    assets.room = Some(4096 + 2048);
    let mut view = r.scene_view(&scene, &assets, &props([false, true, false])).unwrap();
    let runtime = Runtime::new(Arc::new(scene), props([false, true, false]));
    assert_eq!(drawn(r, &mut view, &runtime), [NONE; 3], "the copy that stays and the shown one do not fit");
    assert!(view.left_out()[0].starts_with("the layer b was left out"), "{:?}", view.left_out());
}

fn coded(kind: image::ExtendedColorType, bytes: usize) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image::write_buffer_with_format(&mut out, &vec![200; bytes], SIDE, SIDE, kind, ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn a_picture_is_held_to_the_limits_by_its_coded_and_its_drawn_size() {
    let scene = scene();
    let tried = |file: Vec<u8>, most: u64, room: u64| {
        let mut limits = reiwand_render::picture_limits();
        limits.max_alloc = Some(most);
        let (mut assets, mut pictures) = (SceneAssets::default(), Pictures::new(room, limits));
        let read = |_: &str| Ok(file.clone());
        pictures.add::<ImageError>((&mut assets, "a", &scene.assets["a"]), read, still).map(|_| assets)
    };
    let gray = coded(image::ExtendedColorType::L8, 1024);
    assert!(tried(gray.clone(), 4096, 4096).is_ok(), "1 KiB coded, 4 KiB drawn: allowed");
    assert!(
        tried(gray, 3000, u64::MAX).is_err(),
        "a gray picture counts by the 4 bytes a pixel it is drawn with"
    );
    let deep = coded(image::ExtendedColorType::Rgba16, 8192);
    assert!(tried(deep.clone(), 8192, 0).is_ok_and(|a| a.images["a"].late()), "8 KiB coded: allowed, waits");
    assert!(
        tried(deep, 5000, 0).is_err(),
        "a 16-bit picture counts by its coded size too, also when it waits"
    );
}
