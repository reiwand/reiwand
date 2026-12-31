use image::RgbaImage;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

const TAIL: usize = 8;

pub struct Ready {
    root: PathBuf,
    used: AtomicU64,
}

pub fn key(bytes: &[u8], linear: bool) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(reiwand_core::version().as_bytes());
    hasher.update(&[0, u8::from(linear)]);
    hasher.update(bytes);
    hasher.finalize().to_hex().to_string()
}

fn sized(mut raw: Vec<u8>) -> Option<RgbaImage> {
    let tail = raw.split_off(raw.len().checked_sub(TAIL)?);
    let side = |at: usize| Some(u32::from_le_bytes(tail.get(at..at + 4)?.try_into().ok()?));
    RgbaImage::from_raw(side(0)?, side(4)?, raw).filter(|image| image.as_raw().len() == image.len())
}

impl Ready {
    pub fn new(cache: &Path) -> Self {
        Self { root: cache.join("pictures"), used: AtomicU64::new(0) }
    }

    pub fn read(&self, key: &str) -> Option<RgbaImage> {
        let path = self.root.join(key);
        let (mut file, mut raw) = (File::open(&path).ok()?, Vec::new());
        file.read_to_end(&mut raw).ok()?;
        let image = sized(raw);
        match &image {
            Some(_) => drop(file.set_modified(SystemTime::now())),
            None => drop(fs::remove_file(&path)),
        }
        image
    }

    pub fn write(&self, key: &str, image: &RgbaImage, limit_mb: u32) -> std::io::Result<()> {
        crate::store::private_dir(&self.root)?;
        let mut file = tempfile::Builder::new().prefix(".tmp-").tempfile_in(&self.root)?;
        file.write_all(image.as_raw())?;
        file.write_all(&image.width().to_le_bytes())?;
        file.write_all(&image.height().to_le_bytes())?;
        file.persist(self.root.join(key)).map_err(|e| e.error)?;
        let (bytes, limit) = (image.as_raw().len() as u64 + TAIL as u64, u64::from(limit_mb) << 20);
        if self.used.fetch_add(bytes, Ordering::Relaxed) + bytes > limit {
            self.prune(limit);
        }
        Ok(())
    }

    pub fn prune(&self, limit: u64) {
        let entries = fs::read_dir(&self.root).into_iter().flatten().flatten();
        let mut files: Vec<(i64, u64, PathBuf)> = (entries
            .filter_map(|e| Some((e.metadata().ok()?, e.path()))))
        .filter(|(meta, _)| meta.is_file())
        .map(|(meta, path)| (meta.mtime(), meta.len(), path))
        .collect();
        let mut total: u64 = files.iter().map(|(_, len, _)| len).sum();
        if total > limit {
            files.sort();
            for (_, len, path) in files {
                if total <= limit / 10 * 9 {
                    break;
                }
                if fs::remove_file(path).is_ok() {
                    total -= len;
                }
            }
        }
        self.used.store(total, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(side: u32, shade: u8) -> RgbaImage {
        RgbaImage::from_pixel(side, side / 2, image::Rgba([shade, 2, 3, 255]))
    }

    #[test]
    fn a_written_picture_is_read_back_the_same_and_a_cut_file_is_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let ready = Ready::new(dir.path());
        let image = picture(64, 9);
        let name = key(b"picture", false);
        assert!(ready.read(&name).is_none());
        ready.write(&name, &image, 16).unwrap();
        assert_eq!(ready.read(&name), Some(image));
        assert_ne!(name, key(b"picture", true));
        let path = dir.path().join("pictures").join(&name);
        fs::write(&path, &fs::read(&path).unwrap()[5..]).unwrap();
        assert!(ready.read(&name).is_none() && !path.exists());
    }

    #[test]
    fn the_oldest_pictures_leave_when_the_limit_is_passed() {
        let dir = tempfile::tempdir().unwrap();
        let ready = Ready::new(dir.path());
        let names: Vec<String> = (0..5u8).map(|n| key(&[n], false)).collect();
        for (n, name) in names.iter().enumerate() {
            ready.write(name, &picture(512, n as u8), 64).unwrap();
            let old = SystemTime::now() - std::time::Duration::from_secs(100 - n as u64 * 10);
            File::options()
                .write(true)
                .open(dir.path().join("pictures").join(name))
                .unwrap()
                .set_modified(old)
                .unwrap();
        }
        ready.prune(2 << 20);
        let kept: Vec<bool> = names.iter().map(|name| ready.read(name).is_some()).collect();
        assert_eq!(kept, [false, false, true, true, true]);
    }
}
