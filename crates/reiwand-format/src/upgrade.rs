use crate::archive::raw;
use crate::{Error, Limits, MANIFEST, Result, SIGNATURE, Temp};
use reiwand_scene::upgrade::{FROM, convert};
use serde_json::Value;
use std::fs::File;
use std::io::{BufReader, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const MAX_SCENE: u64 = 8 << 20;

#[derive(Debug, PartialEq, Eq)]
pub enum Upgraded {
    Nothing,
    Done { backup: PathBuf },
}

pub fn backup_of(path: &Path) -> PathBuf {
    path.with_added_extension(FROM.replace("reiwand.scene/", "scene-"))
}

pub fn package(path: &Path) -> Result<Upgraded> {
    let mut archive = ZipArchive::new(BufReader::new(File::open(path)?))?;
    let manifest: Value =
        serde_json::from_slice(&raw(&mut archive, MANIFEST, crate::archive::MAX_MANIFEST)?)?;
    let scened = matches!(manifest["kind"].as_str(), Some("scene" | "assets"));
    let Some(entry) = manifest["entry"].as_str().filter(|_| scened) else { return Ok(Upgraded::Nothing) };
    let text = String::from_utf8_lossy(&raw(&mut archive, entry, MAX_SCENE)?).into_owned();
    let failed = |reason: String| Error::Invalid { field: "scene".into(), reason: reason.into() };
    let Some(scene) = convert(&text).map_err(failed)? else { return Ok(Upgraded::Nothing) };
    let mut tmp = Temp::new(path, false)?;
    let mut zip = ZipWriter::new(&mut tmp.file);
    for index in 0..archive.len() {
        let file = archive.by_index_raw(index)?;
        match file.name()?.into_owned() {
            name if name == SIGNATURE => continue,
            name if name == entry => {
                let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
                zip.start_file(name, options)?;
                zip.write_all(scene.as_bytes())?;
            }
            _ => zip.raw_copy_file(file)?,
        }
    }
    zip.finish()?;
    tmp.file.seek(SeekFrom::Start(0))?;
    crate::read(&tmp.file, &Limits::default())?;
    let backup = backup_of(path);
    if !backup.exists() {
        std::fs::copy(path, &backup)?;
    }
    tmp.keep(path)?;
    Ok(Upgraded::Done { backup })
}
