use reiwand_depth::{Asset, MODEL, Places};
use sha2::{Digest, Sha256};

const SIZE: usize = 300_000;

fn body() -> Vec<u8> {
    (0..SIZE).map(|i| (i * 7 % 251) as u8).collect()
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn assets_install_from_files_only_with_their_hash() {
    let dir = tempfile::tempdir().unwrap();
    let places = Places { data: dir.path().join("data"), cache: dir.path().join("cache") };
    let file = dir.path().join("weights.onnx");
    std::fs::write(&file, body()).unwrap();
    let sha: &'static str = hex(&body()).leak();
    let fake = Asset { sha256: sha, file_sha256: sha, bytes: SIZE as u64, ..MODEL };
    let refused = places.install(&MODEL, &file).unwrap_err();
    assert!(refused.to_string().contains("SHA-256 differs"));
    let installed = places.install(&fake, &file).unwrap();
    assert_eq!(installed, places.file(&fake));
    assert!(places.verify(&fake).unwrap() && !places.verify(&MODEL).unwrap_or(true));
    let notice = std::fs::read_to_string(installed.with_file_name("NOTICE.txt")).unwrap();
    assert!(notice.contains("Apache-2.0") && notice.contains(sha) && notice.contains("LICENSE.txt"));
    let license = std::fs::read_to_string(installed.with_file_name("LICENSE.txt")).unwrap();
    assert_eq!(license, MODEL.license_text);
    let jar = dir.path().join("runtime.jar");
    let mut archive = zip::ZipWriter::new(std::fs::File::create(&jar).unwrap());
    for (path, data) in [("ThirdPartyNotices.txt", &b"zlib notice"[..]), ("pkg/lib/libdemo.so", &body()[..])]
    {
        archive.start_file(path, zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut archive, data).unwrap();
    }
    archive.finish().unwrap();
    let packed: &'static str = hex(&std::fs::read(&jar).unwrap()).leak();
    let runtime = Asset {
        id: "demo",
        kind: reiwand_depth::Part::Runtime,
        sha256: packed,
        member: "pkg/lib/libdemo.so",
        notices: "ThirdPartyNotices.txt",
        file: "libdemo.so",
        ..fake
    };
    let stale = places.file(&runtime).with_file_name(".unpack-ab12cd");
    std::fs::create_dir_all(stale.parent().unwrap()).unwrap();
    std::fs::write(&stale, b"left over").unwrap();
    let file = std::fs::File::options().write(true).open(&stale).unwrap();
    file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(7200)).unwrap();
    let library = places.install(&runtime, &jar).unwrap();
    assert!(!stale.exists());
    assert_eq!(std::fs::read(&library).unwrap(), body());
    let notices = std::fs::read_to_string(library.with_file_name("THIRD-PARTY-NOTICES.txt")).unwrap();
    let notice = std::fs::read_to_string(library.with_file_name("NOTICE.txt")).unwrap();
    assert!(notices == "zlib notice" && notice.contains("THIRD-PARTY-NOTICES.txt"), "{notice}");
    assert!(places.library(Some(&library)).first() == Some(&library));
    assert!(places.remove(&runtime).unwrap() && !library.exists() && !places.remove(&runtime).unwrap());
}

#[test]
fn a_download_waits_for_another_one_and_keeps_what_it_installed() {
    let dir = tempfile::tempdir().unwrap();
    let places = Places { data: dir.path().join("data"), cache: dir.path().join("cache") };
    let file = dir.path().join("weights.onnx");
    std::fs::write(&file, body()).unwrap();
    let sha: &'static str = hex(&body()).leak();
    let fake = Asset { sha256: sha, file_sha256: sha, bytes: SIZE as u64, urls: &[], ..MODEL };
    places.install(&fake, &file).unwrap();
    let fetched = places.download(&fake, &mut |_, _| true).unwrap();
    assert_eq!(fetched, places.file(&fake), "an installed asset was fetched again");
    let left = std::fs::read_dir(fetched.parent().unwrap()).unwrap().flatten();
    let names: Vec<String> = left.map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert!(names.iter().all(|n| !n.starts_with(".install-")), "{names:?}");
}
