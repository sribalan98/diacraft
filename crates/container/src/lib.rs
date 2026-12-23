//! DiaCraft container: the bounded ZIP archive and the bounded XML tree that both of DiaCraft's package formats are made of, VSDX (through
//! `diacraft-opc`) and OpenDocument, read and written once for both.
//!
//! It is the front door for hostile files and stands alone at layer 0: it opens no file and no network connection, and a name is a key
//! that never reaches a file system. [`zip`] reads and writes archives, [`xml`] is the tree a save writes back unchanged, [`canon`] the
//! content check, [`par`] the threads, [`inflate`] every stream that is not an archive's entry, and [`base64`], [`entity`], [`text`],
//! [`line_read`] and [`notes`] the small readers the formats share. **Nothing panics, and memory that runs out while an entry is
//! inflated is an error** ([`ContainerError::OutOfMemory`]). Every limit is a constant of [`limits`] and a field of [`Limits`]; what a
//! read cost is counted in a [`Work`], in the units each loop walks. Every error has a [`class`](ContainerError::class), the word of
//! the table of errors, which holds for ODF too.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "header lengths are checked against the ZIP u16 cap by `fits`, and sizes are checked against MAX_PART_BYTES and MAX_PACKAGE_BYTES before the cast"
)]

pub mod base64;
pub mod canon;
pub mod entity;
pub mod limits;
pub mod line_read;
pub mod notes;
pub mod par;
pub mod png_text;
pub mod text;
pub mod work;
pub mod xml;
pub mod zip;

#[cfg(not(test))]
mod fault;
#[cfg(not(any(test, feature = "test-support")))]
mod test_support;

pub use limits::{Limits, XmlLimits};
pub use par::spare;
pub use work::Work;
pub use xml::XmlError;
pub use xml::scan as xml_scan;
pub use zip::inflate;

use std::fmt;

/// Why an archive could not be read or written. Every error has a [`class`](ContainerError::class): the snake-case word of the error
/// table where the table names one, so that a harness compares classes and not wording; where
/// it has none, the class is the one the VSDX reader has always given, and the variant says so.
///
/// Names and messages come from the file, which is hostile: [`Display`](fmt::Display) escapes them, so an error shown in a log or a
/// dialog cannot carry control characters or terminal escapes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContainerError {
    /// The bytes are not a ZIP archive. Class `not_zip`.
    NotZip,
    /// The central directory cannot be read, entries overlap or lie about where they are, an entry fails to inflate, or its size or
    /// checksum is not what the archive says. Class `zip_corrupt`.
    ZipCorrupt { detail: String },
    /// A name with `..`, a leading slash, a backslash or a drive letter. Class `path_traversal`.
    PathTraversal { name: String },
    /// A name that is not a legal name for another reason: empty, longer than the limit, or a Unicode path that disagrees with the name
    /// as written. Class `invalid_part_name` (the spec's table has no word for these).
    InvalidPartName { name: String, reason: &'static str },
    /// An entry inflates past the ratio limit, by what its header says or by the bytes it really holds. Class
    /// `zip_ratio_exceeded`.
    ZipRatioExceeded { name: String, limit: u64 },
    /// An entry larger than its cap, by its header or in fact. Class `part_too_large`.
    PartTooLarge { name: String, limit: u64 },
    /// All parts together larger than the package limit, by their headers or in fact, or an archive to write past 4 GiB. Class
    /// `package_too_large` (the spec's table has no word for the third cap).
    PackageTooLarge { limit: u64 },
    /// More parts than the limit, or more entries than an archive to write can count. Class `too_many_parts`.
    TooManyParts { limit: usize },
    /// A compression method other than stored (0) or deflate (8). Class `unsupported_compression`.
    UnsupportedCompression { name: String, method: String },
    /// An entry is encrypted. Class `encrypted_package`.
    EncryptedPackage { name: String },
    /// Two entries of one name, by the judge's rule of what one name is. Class `duplicate_part`.
    DuplicatePart { first: String, second: String },
    /// An XML part the caller parses could not be read. The class is the XML one.
    Xml { part: String, error: XmlError },
    /// Memory ran out while an entry was being read or the archive written: reported, not an abort. Class `out_of_memory`.
    OutOfMemory { what: String },
}

impl ContainerError {
    /// The class word. See the variants for which come from the spec and which are the reader's own.
    pub fn class(&self) -> &'static str {
        match self {
            ContainerError::NotZip => "not_zip",
            ContainerError::ZipCorrupt { .. } => "zip_corrupt",
            ContainerError::PathTraversal { .. } => "path_traversal",
            ContainerError::InvalidPartName { .. } => "invalid_part_name",
            ContainerError::ZipRatioExceeded { .. } => "zip_ratio_exceeded",
            ContainerError::PartTooLarge { .. } => "part_too_large",
            ContainerError::PackageTooLarge { .. } => "package_too_large",
            ContainerError::TooManyParts { .. } => "too_many_parts",
            ContainerError::UnsupportedCompression { .. } => "unsupported_compression",
            ContainerError::EncryptedPackage { .. } => "encrypted_package",
            ContainerError::DuplicatePart { .. } => "duplicate_part",
            ContainerError::Xml { error, .. } => error.class(),
            ContainerError::OutOfMemory { .. } => "out_of_memory",
        }
    }
}

impl fmt::Display for ContainerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContainerError::NotZip => write!(f, "not a ZIP archive"),
            ContainerError::ZipCorrupt { detail } => write!(f, "the ZIP archive is damaged: {}", detail.escape_debug()),
            ContainerError::PathTraversal { name } => write!(f, "item name \"{}\" would leave the package", name.escape_debug()),
            ContainerError::InvalidPartName { name, reason } => write!(f, "item name \"{}\" is not a legal name: {reason}", name.escape_debug()),
            ContainerError::ZipRatioExceeded { name, limit } => {
                write!(f, "part \"{}\" inflates more than {limit} times its size", name.escape_debug())
            }
            ContainerError::PartTooLarge { name, limit } => write!(f, "part \"{}\" is larger than {limit} bytes", name.escape_debug()),
            ContainerError::PackageTooLarge { limit } => write!(f, "the parts together are larger than {limit} bytes"),
            ContainerError::TooManyParts { limit } => write!(f, "the package has more than {limit} parts"),
            ContainerError::UnsupportedCompression { name, method } => write!(
                f,
                "part \"{}\" uses compression method {}, and only stored and deflate are allowed",
                name.escape_debug(),
                method.escape_debug()
            ),
            ContainerError::EncryptedPackage { name } => write!(f, "part \"{}\" is encrypted", name.escape_debug()),
            ContainerError::DuplicatePart { first, second } => {
                write!(f, "items \"{}\" and \"{}\" are the same name", first.escape_debug(), second.escape_debug())
            }
            ContainerError::Xml { part, error } => write!(f, "\"{}\": {error}", part.escape_debug()),
            ContainerError::OutOfMemory { what } => write!(f, "there was not enough memory for {}", what.escape_debug()),
        }
    }
}

impl std::error::Error for ContainerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ContainerError::Xml { error, .. } => Some(error),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/container/src/lib/fault.rs"]
mod fault;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/container/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/container/src/lib/kani_proofs.rs"]
mod kani_proofs;
