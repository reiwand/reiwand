use std::path::{Path, PathBuf};
use std::sync::Mutex;

static BROKEN: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

pub(crate) fn first(path: &Path) -> bool {
    let mut broken = crate::lock(&BROKEN);
    let first = !broken.iter().any(|p| p == path);
    first.then(|| broken.push(path.to_owned())).is_some()
}

#[cfg(test)]
#[test]
fn a_broken_sound_file_is_reported_once_however_often_its_track_loops() {
    let (broken, other) = (Path::new("/broken.ogg"), Path::new("/other.ogg"));
    assert!(first(broken) && !first(broken) && !first(broken));
    assert!(first(other), "another file was not reported");
}
