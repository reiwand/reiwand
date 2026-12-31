use super::{FIXTURES, ask, open};
use crate::extras::Extras;
use crate::{library, pack, props, store};
use serde_json::{Value, json};
use std::fs::{self, File};
use std::os::fd::AsRawFd;
use std::path::Path;

pub(super) fn chosen_files_and_folders() {
    let source = tempfile::tempdir().unwrap();
    fs::copy(Path::new(FIXTURES).join("green-64x32.png"), source.path().join("sky.png")).unwrap();
    let layers = json!([{ "id": "sky", "type": "image", "image": "sky" }]);
    let mut text = json!({ "schema": reiwand_scene::SCHEMA, "canvas": { "size": [64, 32] },
        "assets": { "sky": { "path": "sky.png" } }, "layers": layers });
    reiwand_fill::complete(reiwand_fill::Format::Scene, &mut text);
    fs::write(source.path().join("scene.json"), text.to_string()).unwrap();
    let properties = json!({ "photo": { "type": "file", "default_asset": "sky" },
        "album": { "type": "folder", "every": 60, "pick": "sequence", "accept": ["image"] } });
    let mut manifest = json!({ "schema": reiwand_format::SCHEMA, "id": "org.example.album", "version": "1.0.0",
        "title": "Album", "license": "CC0-1.0", "kind": "scene", "entry": "scene.json",
        "content": { "rating": "general" }, "photosensitive": false, "origin": { "kind": "original" },
        "properties": properties, "requires": { "features": ["folder", "properties"] } });
    reiwand_fill::manifests::complete(&mut manifest);
    fs::write(source.path().join("manifest.json"), manifest.to_string()).unwrap();
    let built = source.path().join("album.wpak");
    reiwand_format::build(source.path(), &built, &reiwand_format::Limits::default()).unwrap();
    let uid = store::store(&mut File::open(&built).unwrap(), "album.wpak").unwrap().0;
    let path = library::with(|lib| Ok(lib.item(&uid)?.path)).unwrap();
    let pack = pack::load(&path).unwrap();
    let bands = open("bands-640x180.png");
    let chosen = ask(
        json!({ "op": "choose", "uid": uid, "key": "photo", "fd": bands.as_raw_fd(), "name": "bands.png" }),
    );
    assert!(Path::new(chosen.as_str().unwrap()).is_file(), "{chosen}");
    let clip = open("magenta-64x32.webm");
    let refused = ask(
        json!({ "op": "choose", "uid": uid, "key": "photo", "fd": clip.as_raw_fd(), "name": "clip.webm" }),
    );
    assert_eq!(refused["id"], json!("android.not_accepted"), "an image property takes no video");
    let gathered = |at| Extras::gather(&pack, (&props::values(&pack), &[]), at, &Extras::default());
    let sky = gathered(0).assets(&pack).images["sky"].size();
    assert_eq!(sky, (640, 180), "the chosen picture replaces the default one");
    let plan = ask(json!({ "op": "folder", "uid": uid, "key": "album", "tree": "content://tree/photos" }));
    let dir = Path::new(plan["dir"].as_str().unwrap()).to_owned();
    assert_eq!((&plan["accept"], &plan["max"]), (&json!(["image"]), &json!(1000)));
    assert_eq!(
        ask(json!({ "op": "folded", "uid": uid, "key": "album" }))["id"],
        json!("android.folder_nothing")
    );
    for name in ["a.png", "b.png"] {
        fs::copy(Path::new(FIXTURES).join("green-64x32.png"), dir.join(name)).unwrap();
    }
    fs::copy(Path::new(FIXTURES).join("magenta-64x32.webm"), dir.join("c.webm")).unwrap();
    assert_eq!(ask(json!({ "op": "folded", "uid": uid, "key": "album" })), json!(dir));
    let mirrors = ask(json!({ "op": "mirrors" }));
    assert_eq!(mirrors[0]["plan"]["tree"], json!("content://tree/photos"));
    let (first, second) = (gathered(0), gathered(60));
    assert_eq!((first.next, second.next), (Some(60), Some(120)), "a folder turns at its own pace");
    assert!(!first.same(&second) && first.same(&gathered(59)));
    assert_eq!(first.assets(&pack).images["album"].size(), (64, 32));
    let released = ["photo", "album"].map(|key| ask(json!({ "op": "unchoose", "uid": uid, "key": key })));
    assert_eq!(
        released,
        [Value::Null, json!("content://tree/photos")],
        "the folder hands back its permission"
    );
    assert!(!dir.exists() && ask(json!({ "op": "mirrors" })) == json!([]));
    assert_eq!(gathered(0).assets(&pack).images["sky"].size(), (64, 32));
    assert_eq!(ask(json!({ "op": "remove", "uids": [uid] })), Value::Null);
}

#[test]
fn mature_packages_in_repositories_are_labelled_and_hidden_when_asked() {
    let rated = |id: &str, rating: Option<&str>| reiwand_store::Item {
        repo_id: "r".into(),
        repo_name: "Studio".into(),
        id: id.into(),
        author: None,
        release: reiwand_store::Release {
            content: rating.map(|r| reiwand_store::Rated { rating: r.into(), descriptors: Vec::new() }),
            ..Default::default()
        },
        versions: Vec::new(),
        installed: Vec::new(),
        featured: id == "calm",
    };
    let found = || vec![rated("calm", Some("general")), rated("storm", Some("mature")), rated("old", None)];
    assert_eq!(crate::repos::listed(found(), false, &[])[0]["featured"], true);
    let shown = |hide| {
        let listed = crate::repos::listed(found(), hide, &[]);
        let row = |i: &Value| (i["id"].as_str().unwrap().to_owned(), i["mature"].as_bool().unwrap());
        listed.as_array().unwrap().iter().map(row).collect::<Vec<_>>()
    };
    let all = [("calm".to_owned(), false), ("storm".into(), true), ("old".into(), false)];
    assert_eq!(shown(false), all);
    assert_eq!(shown(true), [all[0].clone(), all[2].clone()]);
}

#[test]
fn a_chosen_sound_is_known_by_its_first_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let mut wav =
        b"RIFF\x34\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x40\x1f\0\0\x01\0\x08\0data\x10\0\0\0"
            .to_vec();
    wav.extend([0x80; 16]);
    let (tone, noise) = (dir.path().join("tone"), dir.path().join("noise"));
    fs::write(&tone, wav).unwrap();
    fs::write(&noise, b"OggS and nothing else").unwrap();
    assert_eq!(crate::chosen::kind(&tone), Some("audio"));
    assert_eq!(crate::chosen::kind(&noise), None);
}

#[test]
fn an_opus_sound_is_a_sound_whatever_its_name() {
    let page = |flags: u8, granule: u64, packet: &[u8]| {
        let fixed = [&b"OggS\0"[..], &[flags], &granule.to_le_bytes(), &7u32.to_le_bytes(), &[0; 8]].concat();
        let mut page = [fixed, vec![1, packet.len() as u8], packet.to_vec()].concat();
        let crc = page.iter().fold(0u32, |crc, &b| {
            (0..8).fold(
                crc ^ u32::from(b) << 24,
                |c, _| if c >> 31 == 1 { c << 1 ^ 0x04c1_1db7 } else { c << 1 },
            )
        });
        page[22..26].copy_from_slice(&crc.to_le_bytes());
        page
    };
    let head = [&b"OpusHead\x01\x02"[..], &312u16.to_le_bytes(), &48_000u32.to_le_bytes(), &[0; 3]].concat();
    let opus = [page(2, 0, &head), page(4, 48_000 * 3 + 312, b"x")].concat();
    let dir = tempfile::tempdir().unwrap();
    for name in ["song.opus", "song.ogg", "chosen"] {
        let file = dir.path().join(name);
        fs::write(&file, &opus).unwrap();
        assert_eq!(crate::chosen::kind(&file), Some("audio"), "{name}");
    }
}
