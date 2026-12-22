//! What a file looked like when a session read it or wrote it: its size and its modified time.

use std::path::Path;
use std::time::SystemTime;

/// What a file looked like when a session read it or wrote it: its size and its modified time. A save compares it with the file as it is on the
/// disk, and a file that differs has been changed by something else since.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileStamp {
    pub(super) len: u64,
    /// `None` where the system gives no modified time: the size is all there is to compare.
    modified: Option<SystemTime>,
}

impl FileStamp {
    /// The stamp of a file whose metadata this is.
    pub(super) fn of(meta: &std::fs::Metadata) -> FileStamp {
        FileStamp { len: meta.len(), modified: meta.modified().ok() }
    }

    /// The stamp of a file that has a size and no modified time: one in memory ([`crate::memfs`]), which is compared by its size alone.
    pub(crate) fn sized(len: u64) -> FileStamp {
        FileStamp { len, modified: None }
    }

    /// The stamp of the regular file at `path` now (a link is followed, as a read follows it); `None` when it is not there or not a file.
    pub(crate) fn of_path(path: &Path) -> Option<FileStamp> {
        if crate::memfs::active() {
            return crate::memfs::stamp(path);
        }
        std::fs::metadata(path).ok().filter(std::fs::Metadata::is_file).map(|meta| FileStamp::of(&meta))
    }
}
