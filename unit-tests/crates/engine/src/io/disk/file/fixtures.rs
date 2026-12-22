//! Test entry points of the file reader.

use std::path::Path;

use super::{FileError, read_opened_stamped};

/// [`read_file`] without its first look: opens `path` and reads what it opened if that is a regular file. The part of `read_file` that
/// answers for a path that changed after the first look, which a test cannot time and so runs on its own.
pub(crate) fn read_opened(path: &Path, max_bytes: u64) -> Result<Vec<u8>, FileError> {
    read_opened_stamped(path, max_bytes, "").map(|(bytes, _)| bytes)
}
