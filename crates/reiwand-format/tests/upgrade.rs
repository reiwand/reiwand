mod common;

use common::manifest;
use reiwand_format::upgrade::{folder, kept, original, package, packages, signer};
use reiwand_format::{Kind, Limits, Signer, build, keygen, open, sha256_file, verify_package};
use std::fs;
use std::io::Write;
use std::path::Path;

const SCENE: &str = r#"{"schema": "reiwand.scene/2", "canvas": {"size": [64, 32]},
    "assets": {"sky": {"path": "assets/sky.png"}},
    "layers": [{ "id": "sky", "type": "image", "image": "sky"}]}"#;

fn source(dir: &Path, schema: &str) {
    fs::create_dir_all(dir.join("assets")).unwrap();
    fs::write(dir.join("manifest.json"), manifest(Kind::Scene).to_json().unwrap()).unwrap();
    fs::write(dir.join("scene.json"), common::whole(SCENE).replacen("reiwand.scene/2", schema, 1)).unwrap();
    fs::write(dir.join("preview.webp"), b"RIFF\0\0\0\0WEBP").unwrap();
    fs::write(dir.join("assets/sky.png"), vec![7u8; 5000]).unwrap();
}

fn sign(dir: &Path, signer: &Signer) {
    let json = fs::read(dir.join("manifest.json")).unwrap();
    let files = reiwand_format::source_digest(dir).unwrap();
    let comment = reiwand_format::manifest_comment("org.example.sunset", "1.0.0", &files);
    let sig = signer.sign_noted(&json, &comment, &reiwand_format::manifest_note(&json)).unwrap();
    fs::write(dir.join("manifest.json.minisig"), sig).unwrap();
}

fn pack(dir: &Path, out: &Path, skip: &str) {
    let names = ["manifest.json", "manifest.json.minisig", "scene.json", "preview.webp", "assets/sky.png"];
    let bytes = common::zip(|zip| {
        for name in names.iter().filter(|name| **name != skip && dir.join(name).exists()) {
            zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(&fs::read(dir.join(name)).unwrap()).unwrap();
        }
    });
    fs::write(out, bytes).unwrap();
}

#[test]
fn stored_packages_of_the_previous_format_are_converted_beside_their_originals() {
    let tmp = tempfile::tempdir().unwrap();
    let (old, new, lib) = (tmp.path().join("old"), tmp.path().join("new"), tmp.path().join("lib/deep"));
    let limits = Limits::default();
    fs::create_dir_all(&lib).unwrap();
    source(&old, "reiwand.scene/1");
    source(&new, "reiwand.scene/2");
    let (plain, signed, now, broken) =
        (lib.join("plain.wpak"), lib.join("signed.wpak"), lib.join("now.wpak"), lib.join("broken.wpak"));
    pack(&old, &plain, "");
    pack(&new, &now, "");
    pack(&old, &broken, "assets/sky.png");
    let keys = keygen(None).unwrap();
    sign(&old, &Signer::new(&keys.secret, None).unwrap());
    pack(&old, &signed, "");
    let public = reiwand_format::public_key(&keys.public).unwrap();
    let pairs = [(keys.fingerprint.as_str(), public.as_str())];
    let before = |path: &Path| (fs::read(path).unwrap(), sha256_file(path).unwrap());
    let (was_signed, was_now, was_broken) = (before(&signed), before(&now), before(&broken));
    assert!(open(&signed, &limits).unwrap_err().to_string().contains("reiwand.scene/1"));

    let mut done = Vec::new();
    packages(tmp.path().join("lib").as_path(), &limits, &mut done);
    done.sort_by(|a, b| a.0.cmp(&b.0));
    let names: Vec<_> = done.iter().map(|(path, result)| (path.clone(), result.is_ok())).collect();
    assert_eq!(names, [(broken.clone(), false), (plain.clone(), true), (signed.clone(), true)]);
    assert!(done[0].1.as_ref().unwrap_err().to_string().contains("assets/sky.png"));

    for path in [&plain, &signed] {
        let mut package = open(path, &limits).unwrap();
        assert_eq!(package.scene().unwrap().schema, "reiwand.scene/2");
        assert!(verify_package(&mut package, &pairs).is_err(), "the converted copy is not what was signed");
        assert_eq!(original(path), kept(path));
    }
    assert_eq!(before(&kept(&signed)), was_signed, "the original stays byte for byte");
    assert_eq!(signer(&original(&signed), &pairs).unwrap(), keys.fingerprint);
    assert!(signer(&original(&plain), &pairs).is_err());
    assert_eq!(before(&now), was_now);
    assert_eq!((before(&broken), original(&broken)), (was_broken, broken.clone()));
    assert_eq!(fs::read_dir(&lib).unwrap().count(), 6);

    let converted = before(&signed);
    let mut again = Vec::new();
    packages(tmp.path().join("lib").as_path(), &limits, &mut again);
    assert_eq!(
        again.iter().filter(|(_, result)| result.is_ok()).count(),
        0,
        "a second start converts nothing"
    );
    assert_eq!((before(&signed), before(&kept(&signed))), (converted, was_signed));
    assert_eq!(package(&now, &limits).unwrap(), None);
    assert_eq!(package(&lib.join("none.wpak"), &limits).unwrap(), None);
}

#[test]
fn a_working_folder_of_the_previous_format_is_converted_and_still_packs() {
    let tmp = tempfile::tempdir().unwrap();
    let (dir, limits) = (tmp.path().join("dusk"), Limits::default());
    source(&dir, "reiwand.scene/1");
    let old = fs::read(dir.join("scene.json")).unwrap();
    assert!(build(&dir, tmp.path().join("no.wpak"), &limits).is_err());
    let beside = folder(&dir).unwrap().unwrap();
    assert_eq!(beside, tmp.path().canonicalize().unwrap().join("dusk.scene.json.format-1"));
    assert_eq!(fs::read(&beside).unwrap(), old);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 4, "nothing is added inside the folder");
    build(&dir, tmp.path().join("dusk.wpak"), &limits).unwrap();
    assert_eq!(folder(&dir).unwrap(), None);
    assert_eq!(folder(&tmp.path().join("none")).unwrap(), None);
}
