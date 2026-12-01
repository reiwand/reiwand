use crate::{Error, Result};
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

pub struct Temp {
    path: PathBuf,
    pub file: File,
}

impl Temp {
    pub fn new(dest: &Path, private: bool) -> Result<Temp> {
        let dir = dest.parent().ok_or_else(|| Error::Blocked(dest.into()))?;
        DirBuilder::new().recursive(true).mode(if private { 0o700 } else { 0o755 }).create(dir)?;
        let path = dir.join(format!(".tmp-{}-{}", process::id(), COUNTER.fetch_add(1, Ordering::Relaxed)));
        let mode = if private { 0o600 } else { 0o644 };
        let file = OpenOptions::new().read(true).write(true).create_new(true).mode(mode).open(&path)?;
        Ok(Temp { path, file })
    }

    pub fn keep(self, dest: &Path) -> Result<()> {
        self.file.sync_all()?;
        fs::rename(&self.path, dest)?;
        Ok(File::open(dest.parent().ok_or_else(|| Error::Blocked(dest.into()))?)?.sync_all()?)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

pub fn place(dest: &Path, private: bool, fill: impl FnOnce(&mut File) -> Result<()>) -> Result<()> {
    let mut tmp = Temp::new(dest, private)?;
    fill(&mut tmp.file)?;
    tmp.keep(dest)
}
