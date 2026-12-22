//! Writing a package: the ZIP container, from parts and a content types stream.
//!
//! [`PackageWriter`] is the other half of [`crate::Package`]: what it writes, the reader of this crate reads back as the same parts, and
//! its documentation lists what it promises. The ZIP container itself is written by the container crate's `ArchiveWriter`; what is
//! here is OPC: the names, the content types and the choice of method.

mod folded;
mod package_writer;

pub use package_writer::{PackageWriter, item_name};

use std::fmt;

use crate::error::OpcError;

/// Why a package could not be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// A part name the reader would refuse. Class `invalid_part_name`.
    InvalidPartName { name: String },
    /// Two part names that compare equal. Class `duplicate_part`.
    DuplicatePart { name: String },
    /// A part name that is a path prefix of another part's. Class `part_name_prefix`.
    PartNamePrefix { name: String },
    /// A part the content types stream gives no type. Class `missing_content_type`.
    NoContentType { name: String },
    /// A content types stream that does not read. Class `xml_malformed`.
    BadContentTypes(OpcError),
    /// More than 65,535 items: past what a plain ZIP end record holds. Class `too_many_parts`.
    TooMany,
    /// A part or the archive past 4 GiB. Class `package_too_large`.
    TooLarge,
    /// Memory for the archive could not be had. Class `out_of_memory`.
    OutOfMemory,
    /// The compressor failed. Class `zip_corrupt`.
    Compress,
}

impl WriteError {
    /// The class word, the spec's where it has one.
    pub fn class(&self) -> &'static str {
        match self {
            WriteError::InvalidPartName { .. } => "invalid_part_name",
            WriteError::DuplicatePart { .. } => "duplicate_part",
            WriteError::PartNamePrefix { .. } => "part_name_prefix",
            WriteError::NoContentType { .. } => "missing_content_type",
            WriteError::BadContentTypes(e) => e.class(),
            WriteError::TooMany => "too_many_parts",
            WriteError::TooLarge => "package_too_large",
            WriteError::OutOfMemory => "out_of_memory",
            WriteError::Compress => "zip_corrupt",
        }
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::InvalidPartName { name } => write!(f, "\"{}\" cannot be the name of a part of a package", name.escape_debug()),
            WriteError::DuplicatePart { name } => write!(f, "two parts are called \"{}\", or names that differ only in case", name.escape_debug()),
            WriteError::PartNamePrefix { name } => write!(f, "the part \"{}\" is also the folder of another part", name.escape_debug()),
            WriteError::NoContentType { name } => write!(f, "the part \"{}\" has no content type", name.escape_debug()),
            WriteError::BadContentTypes(e) => write!(f, "the content types do not read: {e}"),
            WriteError::TooMany => write!(f, "the package would hold more than 65,535 parts"),
            WriteError::TooLarge => write!(f, "the package would be larger than 4 GiB"),
            WriteError::OutOfMemory => write!(f, "there is not enough memory to write the package"),
            WriteError::Compress => write!(f, "a part could not be compressed"),
        }
    }
}

impl std::error::Error for WriteError {}
