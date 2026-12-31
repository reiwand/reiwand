mod fixture;

use fixture::{DUSK, NOW, Repo, signer};
use reiwand_format::upgrade::{kept, signer as signed_by};
use reiwand_format::{Limits, manifest_comment, manifest_note, open, sha256_file, source_digest};
use reiwand_store::{FileFetch, add, add_repo, install, installed};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn earlier(repo: &Repo) -> PathBuf {
    repo.add_scene("org.example.other", "1.0.0");
    let src = repo.tmp.path().join("scene-org.example.other-1.0.0");
    let manifest = fs::read_to_string(src.join("manifest.json")).unwrap().replace("org.example.other", DUSK);
    fs::write(src.join("manifest.json"), &manifest).unwrap();
    let scene = fs::read_to_string(src.join("scene.json")).unwrap();
    fs::write(src.join("scene.json"), scene.replacen("reiwand.scene/2", "reiwand.scene/1", 1)).unwrap();
    fs::remove_file(src.join("manifest.json.minisig")).unwrap();
    let comment = manifest_comment(DUSK, "1.0.0", &source_digest(&src).unwrap());
    let note = manifest_note(manifest.as_bytes());
    let sig = signer(&repo.author).sign_noted(manifest.as_bytes(), &comment, &note).unwrap();
    fs::write(src.join("manifest.json.minisig"), sig).unwrap();
    let out = repo.tmp.path().join("earlier.wpak");
    let mut zip = zip::ZipWriter::new(fs::File::create(&out).unwrap());
    for name in ["manifest.json", "manifest.json.minisig", "preview.png", "scene.json"] {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(&fs::read(src.join(name)).unwrap()).unwrap();
    }
    zip.finish().unwrap();
    out
}

fn schema(path: &Path) -> String {
    open(path, &Limits::default()).unwrap().scene().unwrap().schema
}

#[test]
fn a_repository_lists_a_package_of_the_previous_format_and_installing_converts_it() {
    let repo = Repo::new();
    let wpak = earlier(&repo);
    assert!(open(&wpak, &Limits::default()).is_err());
    let (bytes, sha) = (fs::read(&wpak).unwrap(), sha256_file(&wpak).unwrap());
    let added = add(&repo.dir, &wpak, Some("studio"), NOW).unwrap();
    assert_eq!((added.release.sha256.as_str(), added.release.size), (sha.as_str(), bytes.len() as u64));
    assert_eq!(added.author.as_deref(), Some("studio"));
    let served = repo.dir.join("packages").join(DUSK).join("1.0.0.wpak");
    assert_eq!(fs::read(&served).unwrap(), bytes, "the repository serves what its author signed");
    assert_eq!(fs::read(&wpak).unwrap(), bytes, "the file that was added is left as it was");
    repo.publish(NOW);

    let repo_id = add_repo(&repo.data, &FileFetch, &repo.url(), NOW).unwrap().repo_id;
    let spec = format!("{repo_id}/{DUSK}@1.0.0");
    let done = install(&repo.data, &FileFetch, &spec, NOW, false, false).unwrap();
    assert_eq!(schema(&done.path), "reiwand.scene/2");
    assert_eq!(fs::read(kept(&done.path)).unwrap(), bytes, "the original is kept beside");
    assert_eq!((done.sha256.as_str(), done.size), (sha.as_str(), bytes.len() as u64));
    let author = fixture::pair(&repo.author);
    assert_eq!(done.signer.as_deref(), signed_by(&kept(&done.path), &[author]).ok().as_deref());
    assert!(done.signer.is_some());
    let stamp = fs::metadata(&done.path).unwrap().modified().unwrap();
    assert_eq!(install(&repo.data, &FileFetch, &spec, NOW, false, false).unwrap(), done);
    assert_eq!(fs::metadata(&done.path).unwrap().modified().unwrap(), stamp, "whole: not fetched again");
    assert_eq!(installed(&repo.data).unwrap(), [done]);

    let mut tampered = bytes.clone();
    let at = tampered.windows(4).rposition(|w| w == b"PK\x01\x02").unwrap();
    tampered[at - 1] ^= 1;
    fs::write(&wpak, tampered).unwrap();
    assert!(add(&Repo::new().dir, &wpak, Some("studio"), NOW).is_err());
}
