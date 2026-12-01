use crate::Kind;
use crate::packages::{Reading, read_package};
use reiwand_core::message::said;
use reiwand_format::upgrade::package;
use std::path::Path;

pub(crate) fn read(path: &Path) -> Option<Reading> {
    let failed = package(path).err();
    let mut reading = read_package(Kind::Package, path)?;
    if let Some(why) = failed.filter(|_| reading.error.is_some()) {
        reading.error = Some(
            said(
                "library.not_upgraded",
                "this package could not be converted to the current scene format: %1",
                &[&why],
            )
            .to_string(),
        );
    }
    Some(reading)
}
