//! What a start remembers about graphics tests that never returned.
//!
//! A driver that crashes the process or blocks while [`graphics::probe`](crate::graphics::probe) tests an adapter ends the start with nothing
//! said, and the next start would test the same adapter and end the same way: the tries of [`fallback`](crate::fallback) help only when a try
//! returns an error. So a start writes a [`Marker`] before each test ([`Store::begin`]), locked while the test runs and removed when it returns
//! ([`Marker::done`]). The next start ([`Store::open`]) puts the adapter of a marker it can lock, a start that is gone, on the left-out list,
//! which every try leaves out ([`Memory`](crate::graphics::Memory)). A marker it cannot lock belongs to a start still running, such as several
//! drawings opened at once from the file manager, and is not blamed. `docs/architecture.md` gives the files and the list's limits.
//!
//! None of this can stop a start: a file that is no use, or a folder that cannot be written, is a line in the log.

mod store;

pub use store::{HEADER, LEFT_OUT_FILE, MARKER_PREFIX, MARKER_SUFFIX, MOST_LEFT_OUT, Parsed, Store, describe, format_file, parse_file};

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

/// The marker of a test that is running ([`Store::begin`]). Dropped without [`Marker::done`] it stays on the disk, as a crash leaves it (its lock goes with the handle).
#[derive(Debug)]
pub struct Marker {
    held: Option<(PathBuf, File)>,
}

impl Marker {
    /// The test returned: removes the marker. A marker that cannot be removed is a line in the log (the next start would blame the adapter).
    pub fn done(self) {
        if let Some((path, file)) = self.held {
            if let Err(why) = remove(&path) {
                log::warn!("graphics: {why}");
            }
            drop(file);
        }
    }
}

/// Removes `path`; a file that is not there is removed already.
fn remove(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(format!("{} could not be removed: {e}", path.display())),
        _ => Ok(()),
    }
}
