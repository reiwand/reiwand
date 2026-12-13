use std::fs::File;
use std::io::{Error, ErrorKind, Result};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tempfile::NamedTempFile;

static RUN: Mutex<Option<(PathBuf, File)>> = Mutex::new(None);

fn root() -> Result<PathBuf> {
    let cache = dirs::cache_dir().ok_or_else(|| Error::new(ErrorKind::NotFound, "no cache folder"))?;
    let root = cache.join("reiwand").join("scratch");
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&root)?;
    Ok(root)
}

fn claim(root: &Path) -> Result<(PathBuf, File)> {
    loop {
        let (lock, path) =
            tempfile::Builder::new().prefix("run-").suffix(".lock").tempfile_in(root)?.keep()?;
        lock.try_lock().map_err(Error::from)?;
        if std::fs::metadata(&path).is_ok_and(|m| m.ino() == lock.metadata().map_or(0, |l| l.ino())) {
            let dir = path.with_extension("");
            std::fs::DirBuilder::new().mode(0o700).create(&dir)?;
            return Ok((dir, lock));
        }
    }
}

pub fn dir() -> Result<PathBuf> {
    let mut run = RUN.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((dir, _)) = run.as_ref().filter(|(dir, _)| dir.is_dir()) {
        return Ok(dir.clone());
    }
    let claimed = claim(&root()?)?;
    let dir = claimed.0.clone();
    *run = Some(claimed);
    Ok(dir)
}

pub fn file(suffix: &str) -> Result<NamedTempFile> {
    tempfile::Builder::new().prefix(".tmp-").suffix(suffix).tempfile_in(dir()?)
}

pub fn sweep() {
    if let Ok(root) = root() {
        sweep_in(&root);
    }
}

fn remove(path: &Path) {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() => drop(std::fs::remove_dir_all(path)),
        Ok(_) => drop(std::fs::remove_file(path)),
        Err(_) => {}
    }
}

fn sweep_in(root: &Path) {
    let entries: Vec<PathBuf> =
        std::fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()).collect();
    for path in entries {
        if path.extension().is_some_and(|e| e == "lock") {
            let free = File::open(&path).is_ok_and(|f| f.try_lock().is_ok());
            if free {
                remove(&path.with_extension(""));
                remove(&path);
            }
        } else if !path.with_extension("lock").exists() {
            remove(&path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sweep_removes_what_stopped_runs_left_and_keeps_a_running_one() {
        let root = tempfile::tempdir().unwrap();
        let (running, _held) = claim(root.path()).unwrap();
        std::fs::write(running.join("clip.webm"), b"in use").unwrap();
        let (stopped, lock) = claim(root.path()).unwrap();
        std::fs::write(stopped.join("clip.webm"), b"left").unwrap();
        drop(lock);
        std::fs::write(root.path().join(".tmp-AbCd12.mp4"), b"older").unwrap();
        std::fs::create_dir(root.path().join("reiwand-base-42")).unwrap();
        sweep_in(root.path());
        let mut left: Vec<PathBuf> =
            std::fs::read_dir(root.path()).unwrap().map(|e| e.unwrap().path()).collect();
        left.sort();
        assert_eq!(left, [running.clone(), running.with_extension("lock")]);
        assert_eq!(std::fs::read(running.join("clip.webm")).unwrap(), b"in use");
    }
}
