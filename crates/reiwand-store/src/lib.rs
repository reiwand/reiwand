mod admin;
mod asks;
mod authors;
mod broken;
mod browse;
#[cfg(feature = "sign")]
mod bundled;
mod catalog;
mod charter;
mod client;
mod download;
mod entry;
mod featured;
mod fetch;
mod index;
mod install;
mod online;
#[cfg(feature = "sign")]
mod publish;
mod record;
mod registry;
mod release;
mod repo;
mod settings;
pub mod stall;
mod store;
mod update;
#[cfg(feature = "sign")]
pub use admin::sign_root;
pub use admin::{RootStatus, init, rotate_root, status};
pub use asks::asks;
pub use authors::{AUTHORS_FORMAT, Authors, ONLINE, OnlineAuthor, Rotation, Trusted};
pub use browse::{Item, browse, browse_with};
#[cfg(feature = "sign")]
pub use bundled::{Bundled, bundled};
pub use catalog::{Added, add, hide, list, revoke, revoke_key, unrevoke};
pub use charter::Charter;
pub use client::{Outcome, RepoInfo, Update, add_repo, remove_repo, repos, update_repo, verify};
pub use download::{animated, preview, previews, release};
pub use entry::{Blob, ENTRY_FORMAT, Entry, Pin};
pub use featured::{FEATURED_FORMAT, Featured, MAX_FEATURED, Pick, feature, featured};
pub use fetch::{Anchor, Fetch, FileFetch};
pub use index::{
    KINDS_FORMAT, KeyRevocation, Listing, REVOKED_FORMAT, Reason, Revocation, Revoked, Shard, shard_of,
};
pub use install::{Installed, current, install, installed, remove, remove_from};
pub use online::{anchors, drop_author_key, register_author, rotate_author};
#[cfg(feature = "sign")]
pub use publish::{Published, publish};
pub use release::{Needs, Preview, Rated, Release, Wanted};
pub use repo::{Author, Key, Policy, ROOT_FORMAT, Role, Roles, Root, Time, comment};
pub use settings::{Settings, settings};
pub use stall::{Shelved, Stocked, stock};

use reiwand_format::{
    Content, Dependency, Error, Kind, Limits, MANIFEST, MAX_ANIMATED, MAX_THUMBNAIL, Manifest, Package,
    Requires, Result, SIGNATURE, Text, check_data, extension, fingerprint, key_text, open, public_key, read,
    rotation_text, sha256, sha256_file, strict, threshold, valid_id, verify_blocks, verify_package, within,
};
#[cfg(feature = "sign")]
use reiwand_format::{Signer, keygen, peek};

pub(crate) fn ensure(ok: bool, error: impl FnOnce() -> Error) -> Result<()> {
    if ok { Ok(()) } else { Err(error()) }
}

pub(crate) fn refuse(field: &str, reason: reiwand_core::message::Message) -> Error {
    Error::Invalid { field: field.into(), reason: reason.into() }
}

pub(crate) fn require(ok: bool, field: &str, reason: &str) -> Result<()> {
    ensure(ok, || Error::Invalid { field: field.into(), reason: reason.into() })
}
