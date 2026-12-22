//! Why a file was not read.

use std::fmt;

/// Why a file was not read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileError {
    /// Nothing is there, or the path is not one a system can name (a NUL in it, say).
    NotFound,
    /// The system would not let the file be read.
    Denied,
    /// A folder, a device, a pipe or anything else that is not a regular file.
    NotAFile,
    /// Larger than the cap, by its size or by what was read.
    TooLarge { limit: u64 },
    /// The memory for it could not be had.
    OutOfMemory,
    /// Anything else the system said while reading.
    Failed,
    /// The automation roots in force do not let this path be read (`file_access`).
    Refused(crate::file_access::Refusal),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileError::NotFound => write!(f, "there is no such file"),
            FileError::Denied => write!(f, "the file cannot be read: permission was refused"),
            FileError::NotAFile => write!(f, "this is not a file (a folder, a device or a pipe)"),
            FileError::TooLarge { limit } => write!(f, "the file is larger than {limit} bytes"),
            FileError::OutOfMemory => write!(f, "there is not enough memory to read the file"),
            FileError::Failed => write!(f, "the file could not be read"),
            FileError::Refused(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for FileError {}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/file/file_error/tests.rs"]
mod tests;
