use reiwand_scene::upgrade::{FROM, convert};
use std::fs;
use std::path::{Path, PathBuf};

pub fn backup_of(dir: &Path) -> PathBuf {
    dir.with_added_extension(format!("{}.json", FROM.replace("reiwand.scene/", "scene-")))
}

pub(crate) fn scene(dir: &Path, entry: &str) {
    let path = dir.join(entry);
    let Ok(text) = fs::read_to_string(&path) else { return };
    let Ok(Some(new)) = convert(&text) else { return };
    let backup = backup_of(dir);
    if backup.exists() || fs::write(&backup, &text).is_ok() {
        let _ = fs::write(&path, new);
    }
}
