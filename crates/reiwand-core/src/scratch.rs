use std::io::{Error, ErrorKind, Result};
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use tempfile::NamedTempFile;

pub fn dir() -> Result<PathBuf> {
    let cache = dirs::cache_dir().ok_or_else(|| Error::new(ErrorKind::NotFound, "no cache folder"))?;
    let dir = cache.join("reiwand").join("scratch");
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
    Ok(dir)
}

pub fn file(suffix: &str) -> Result<NamedTempFile> {
    tempfile::Builder::new().prefix(".tmp-").suffix(suffix).tempfile_in(dir()?)
}
