use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

type Version = (PathBuf, Option<SystemTime>, Option<u64>);

static BROKEN: Mutex<Vec<Version>> = Mutex::new(Vec::new());

fn version(path: &Path) -> Version {
    let meta = std::fs::metadata(path).ok();
    (path.to_owned(), meta.as_ref().and_then(|m| m.modified().ok()), meta.map(|m| m.len()))
}

pub(crate) fn first(path: &Path) -> bool {
    let (mut broken, now) = (crate::lock(&BROKEN), version(path));
    let first = !broken.contains(&now);
    if first {
        broken.retain(|(p, ..)| p != path);
        broken.push(now);
    }
    first
}

#[cfg(test)]
#[test]
fn a_broken_sound_file_is_reported_once_until_it_changes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (broken, other) = (dir.path().join("broken.ogg"), dir.path().join("other.ogg"));
    std::fs::write(&broken, b"not a sound").unwrap();
    assert!(first(&broken) && !first(&broken) && !first(&broken));
    assert!(first(&other), "another file was not reported");
    std::fs::write(&broken, b"still not a sound, but another one").unwrap();
    assert!(first(&broken), "a changed file was not reported again");
    assert!(!first(&broken));
}
