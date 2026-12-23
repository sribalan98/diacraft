//! DiaCraft's own file format, `.diacraft`: the package of the model, written from its public specification `docs/diacraft-format.md`,
//! which is the authority for every name, default and vector here.
//!
//! A `.diacraft` file is a ZIP package of the whole model: the document part, a part for each page and master, the blobs stored once and
//! `state.xml`; it never holds the file it came from. [`sniff`] recognises a file and [`Kind`] names the three kinds; [`read`] opens a
//! package within [`Limits`], [`write`](fn@write) and [`write_threads`] write one, and [`LazyPackage`] opens one without its pages and
//! masters. Each says what it promises: an open refuses damage in words but loses only the pictures of damaged blobs ([`ReadNote`]), and
//! a save copies every entry whose content did not change ([`Decoded`]). What a newer version wrote is kept (the spec's 5.2, 5.3). Every
//! byte is hostile: what does not fit is refused in words that name what is large, and memory that runs out is an error, not an abort.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod fragment;

mod blobs;
mod decoded;
mod error;
mod kind;
mod limits;
mod manifest;
mod names;
mod numbering;
mod read;
mod state;
mod write;
mod xmlns;

pub use blobs::{BlobTable, stored};
pub use decoded::Decoded;
pub use error::NativeError;
pub use kind::{DEFLATE_LEVEL, FORMAT, Kind, NEWEST_FORMAT, format_of, sniff};
pub use limits::{Limits, MAX_MEMORY};
pub use read::{CACHED_BYTES, CACHED_MASTERS, CacheUse, LazyPackage, Opened, ReadNote, Visit, read};
pub use state::{Ledger, State};
pub use write::{Previous, WriteOptions, Written, preview_of, write, write_threads};

#[cfg(any(test, feature = "test-support", kani))]
#[path = "../../../unit-tests/crates/native/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/native/src/lib/kani_proofs.rs"]
mod kani_proofs;
