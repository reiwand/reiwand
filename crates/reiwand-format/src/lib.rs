mod about;
mod archive;
mod build;
mod check;
mod closer;
mod contents;
mod display;
mod facts;
pub mod features;
#[cfg(feature = "sign")]
mod keys;
mod license;
mod licenses;
mod locale;
mod manifest;
pub mod media;
mod meta;
mod names;
mod needs;
mod origin;
pub mod page;
mod parts;
mod place;
mod read;
mod refusal;
mod renames;
mod said;
mod scenery;
mod scenetexts;
mod shape;
mod sign;
mod source;
pub mod strict;
pub mod upgrade;
mod validate;
pub mod values;
mod version;
mod video;
mod web;
mod weigh;

pub use archive::{Header, MAX_THUMBNAIL, extract, header, peek, thumbnail};
pub use build::{build, build_staged, build_with, sha256, sha256_file};
pub use closer::{PHONE_BYTES, PHONE_PIXELS, PHONE_SIDE, phone_note};
pub use display::{Accent, Display, Flip, Follow, FrameRate, Span};
pub use facts::Facts;
#[cfg(feature = "sign")]
pub use keys::{Keypair, Signer, keygen, sign_rotation, sign_source};
pub use license::{Derivatives, derivatives};
pub use licenses::{KNOWN as KNOWN_LICENSES, condition as license_condition, describe as describe_license};
pub use locale::{ENGINE, LOCALE, MAX_LOCALE_FILE, locale_file, valid_tag};
pub use manifest::{Kind, Manifest, SCHEMA, Strings, manifest_schema};
pub use meta::{Content, Credit, Descriptor, Links, Previews, Rating, Source};
pub use names::{MAX_ASKED, MAX_VOTED, server_repo_name, valid_id, vote_queries, voted};
pub use needs::{Dependency, Gpu, Input, Network, Permissions, Platform, Requires, origin};
pub use origin::{Ancestor, Origin, OriginKind, PROVIDER_LICENSES, Provider};
pub use parts::{MAX_PARTS, PART_KINDS, Part, exists, parts};
pub use place::{Temp, place};
pub use read::{Package, open, read};
pub use refusal::Refusal;
pub use reiwand_core::markup;
pub use reiwand_scene::{Choice, Condition, Control, Preset, Property, Scene, Slider, Text};
pub use renames::{Renames, rename_json};
pub use sign::{
    fingerprint, key_text, manifest_comment, manifest_note, noted_hash, public_key, rotation_text,
    source_digest, threshold, verify_blocks, verify_package,
};
pub use source::{Folder, fill, inspect, locale_names, with_strings};
pub use validate::{
    FileEntry, Limits, MANIFEST, MAX_ANIMATED, SIGNATURE, check_path, extension, validate, within,
};
pub use version::{DATA_VERSION, check_data};
pub use video::{Playback, VIDEO_PROPERTIES};
pub use web::{PresetFile, Web, kept_allowance, web_notice, web_restrict};
pub use weigh::weigh;

use std::path::PathBuf;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{}", self.message())]
    Io(#[from] std::io::Error),
    #[error("{}", self.message())]
    Zip(#[from] zip::result::ZipError),
    #[error("{}", self.message())]
    Json(#[from] serde_json::Error),
    #[error("{}", self.message())]
    Invalid { field: String, reason: Refusal },
    #[error("{}", self.message())]
    UnsafePath(String),
    #[error("{}", self.message())]
    Duplicate(String),
    #[error("{}", self.message())]
    Symlink(String),
    #[error("{}", self.message())]
    Missing(String),
    #[error("{}", self.message())]
    Extension { path: String, kind: Kind },
    #[error("{}", self.message())]
    Limit { what: &'static str, actual: u64, limit: u64 },
    #[error("{}", self.message())]
    Unsupported(String, &'static str),
    #[error("{}", self.message())]
    SizeMismatch(String),
    #[error("{}", self.message())]
    Blocked(PathBuf),
    #[error("{}", self.message())]
    Signature(String),
    #[error("{}", self.message())]
    Key(String),
    #[error("{}", self.message())]
    Expired(String),
    #[error("{}", self.message())]
    Stale(String),
    #[error("{}", self.message())]
    Rollback(String),
    #[error("{}", self.message())]
    Equivocation(u64),
    #[error("{}", self.message())]
    Mismatch(String),
    #[error("{}", self.message())]
    Foreign(String),
    #[error("{}", self.message())]
    Changed(String),
    #[error("{}", self.message())]
    Revoked(String),
    #[error("{}", self.message())]
    NotFound(String),
    #[error("{}", self.message())]
    Exists(String),
    #[error("{}", self.message())]
    Newer(Refusal),
    #[error("{}", self.message())]
    Elsewhere(String),
}

pub(crate) fn ensure(ok: bool, error: impl FnOnce() -> Error) -> Result<()> {
    if ok { Ok(()) } else { Err(error()) }
}

pub(crate) fn refuse(field: &str, reason: reiwand_core::message::Message) -> Error {
    Error::Invalid { field: field.into(), reason: reason.into() }
}

pub(crate) fn require(ok: bool, field: &str, reason: &str) -> Result<()> {
    ensure(ok, || Error::Invalid { field: field.into(), reason: reason.into() })
}
