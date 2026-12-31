use crate::archive::{MAX_MANIFEST, raw};
use crate::{Limits, MANIFEST, Result, check_path, place};
use reiwand_scene::upgrade::upgraded;
use std::fs::{self, File};
use std::io::{BufReader, Read, Seek, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

pub const KEPT: &str = "format-1";
const MAX_SCENE: u64 = 8 << 20;

pub type Converted = (PathBuf, Result<PathBuf>);

pub fn kept(path: &Path) -> PathBuf {
    path.with_added_extension(KEPT)
}

pub fn original(path: &Path) -> PathBuf {
    let kept = kept(path);
    if kept.is_file() { kept } else { path.to_owned() }
}

pub fn remove(path: &Path) -> std::io::Result<()> {
    drop(fs::remove_file(kept(path)));
    fs::remove_file(path)
}

fn entry(manifest: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(manifest).ok()?;
    let entry = value.get("entry")?.as_str()?;
    (entry.ends_with(".json") && entry != MANIFEST && check_path(entry).is_ok()).then(|| entry.to_owned())
}

fn keep(path: &Path, kept: &Path) -> Result<()> {
    if !kept.exists() && fs::hard_link(path, kept).is_err() {
        fs::copy(path, kept)?;
    }
    Ok(())
}

type Found<R> = (ZipArchive<R>, String, String);

fn found<R: Read + Seek>(reader: R) -> Option<Found<R>> {
    let mut archive = ZipArchive::new(reader).ok()?;
    let entry = raw(&mut archive, MANIFEST, MAX_MANIFEST).ok().and_then(|m| entry(&m))?;
    let old = raw(&mut archive, &entry, MAX_SCENE).ok().and_then(|bytes| String::from_utf8(bytes).ok())?;
    Some((archive, entry, upgraded(&old)?))
}

fn write<R: Read + Seek>(found: Found<R>, file: &mut File, limits: &Limits) -> Result<()> {
    let (mut archive, entry, fresh) = found;
    let mut zip = ZipWriter::new(&mut *file);
    for index in 0..archive.len() {
        let part = archive.by_index_raw(index)?;
        if part.name()? != entry.as_str() {
            zip.raw_copy_file(part)?;
            continue;
        }
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .last_modified_time(DateTime::default())
            .unix_permissions(0o644);
        zip.start_file(entry.as_str(), options)?;
        zip.write_all(fresh.as_bytes())?;
    }
    zip.finish()?.flush()?;
    file.rewind()?;
    crate::read(BufReader::new(file.try_clone()?), limits)?;
    Ok(file.rewind()?)
}

pub fn fresh<R: Read + Seek>(old: R, file: &mut File, limits: &Limits) -> Result<bool> {
    let Some(found) = found(old) else { return Ok(false) };
    write(found, file, limits).map(|()| true)
}

pub fn package(path: &Path, limits: &Limits) -> Result<Option<PathBuf>> {
    let Some(found) = File::open(path).ok().and_then(|f| found(BufReader::new(f))) else { return Ok(None) };
    let (kept, mode) = (kept(path), fs::metadata(path)?.permissions().mode());
    place(path, mode & 0o077 == 0, |file| {
        write(found, file, limits)?;
        keep(path, &kept)
    })?;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))?;
    Ok(Some(kept))
}

pub fn folder(dir: &Path) -> Result<Option<PathBuf>> {
    let Ok(dir) = fs::canonicalize(dir) else { return Ok(None) };
    let Some(entry) = fs::read(dir.join(MANIFEST)).ok().and_then(|m| entry(&m)) else { return Ok(None) };
    let path = dir.join(&entry);
    let Some(fresh) = fs::read_to_string(&path).ok().and_then(|text| upgraded(&text)) else {
        return Ok(None);
    };
    let kept = dir.with_added_extension(format!("{}.{KEPT}", entry.replace('/', "-")));
    if !kept.exists() {
        fs::copy(&path, &kept)?;
    }
    place(&path, false, |file| Ok(file.write_all(fresh.as_bytes())?))?;
    Ok(Some(kept))
}

pub fn packages(root: &Path, limits: &Limits, done: &mut Vec<Converted>) {
    let Ok(items) = fs::read_dir(root) else { return };
    for item in items.flatten() {
        let (path, kind) = (item.path(), item.file_type());
        match kind {
            Ok(kind) if kind.is_dir() => packages(&path, limits, done),
            Ok(kind) if kind.is_file() && path.extension().is_some_and(|e| e == "wpak") => {
                done.extend(package(&path, limits).transpose().map(|result| (path, result)));
            }
            _ => {}
        }
    }
}

pub fn signer(path: &Path, keys: &[(&str, &str)]) -> Result<String> {
    signed(BufReader::new(File::open(path)?), keys)
}

pub fn signed<R: Read + Seek>(old: R, keys: &[(&str, &str)]) -> Result<String> {
    use crate::sign::{digest, hashed, manifest_comment, threshold};
    let mut archive = ZipArchive::new(old)?;
    let manifest = raw(&mut archive, MANIFEST, MAX_MANIFEST)?;
    let header: crate::Header = serde_json::from_slice(&manifest)?;
    let sig = String::from_utf8_lossy(&raw(&mut archive, crate::SIGNATURE, MAX_MANIFEST)?).into_owned();
    let mut files = Vec::new();
    for index in 0..archive.len() {
        let mut part = archive.by_index(index)?;
        let name = part.name()?.into_owned();
        if part.is_file() && name != crate::SIGNATURE {
            let mut hasher = crate::build::Hasher::default();
            std::io::copy(&mut part, &mut hasher)?;
            files.push((name, hasher.hex()));
        }
    }
    hashed(&manifest, &sig)?;
    let comment = manifest_comment(&header.id, &header.version, &digest(files)?);
    Ok(threshold(&manifest, &sig, &comment, keys, 1)?.into_iter().next().unwrap_or_default())
}
