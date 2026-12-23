//! A mark this process holds locked.

use std::fs::File;
use std::path::PathBuf;

/// A mark this process holds locked.
#[derive(Debug)]
pub(super) struct Mark {
    pub(super) path: PathBuf,
    /// Held for the lock, which closing the file lets go of.
    pub(super) _locked: File,
}

impl Mark {
    /// Removes the file, while it is still locked: a start that gets the lock afterwards finds it gone.
    pub(super) fn remove(self) {
        if let Err(e) = std::fs::remove_file(&self.path) {
            log::warn!("the mark of a start could not be removed, and it will be reported again ({}): {e}", self.path.display());
        }
    }
}
