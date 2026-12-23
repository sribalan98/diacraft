//! The window's system bin on the desktop: where **Delete file** on a recent drawing's row moves the file.
//!
//! The move is the `trash` crate's call to each platform's own bin, so this program's code has no `unsafe`. Every error of the crate, and a
//! panic, becomes a refusal in words and never the window's second question (delete permanently): it may be a permission or a busy file,
//! which the crate does not tell apart from a missing bin. Only the check made before the move leads there, and what the window checked
//! before it asked (the file is there, it is no folder) is checked again just before the move or the delete.
//!
//! On Windows the crate leaves a file that the Recycle Bin cannot take in its folder and answers with an error (measured on Windows 11). So
//! `desktop_bin.rs` looks at the drive first and can ask the second question, and `safety_net.rs` keeps a copy until the bin's list shows the
//! file; neither is measured on Windows. `docs/commands/file.md`, "Delete file", gives the rules, the copy, the measure and what is assumed.

mod desktop_bin;
mod safety_net;

pub use desktop_bin::DesktopBin;
use safety_net::SafetyNet;

use std::ffi::OsString;
use std::path::PathBuf;

use diacraft_engine::shown;

/// The longest an error's own words are shown, in characters.
const SHOWN_ERROR: usize = 200;

/// The folder of the safety copies, in DiaCraft's folder for state.
pub const COPIES_FOLDER: &str = "deleted-copies";

/// An item the Recycle Bin lists.
#[derive(Clone, Debug)]
struct Listed {
    id: OsString,
    name: OsString,
    /// The folder it was deleted from.
    folder: PathBuf,
    /// When it was deleted, in seconds since 1970.
    deleted: i64,
}

/// The items the bin holds now.
type Listing = Box<dyn Fn() -> Result<Vec<Listed>, String> + Send + Sync>;

/// An error of the file system, as words a refusal can hold.
fn reason(e: &std::io::Error) -> String {
    shown(e.to_string().trim_end_matches('.'), SHOWN_ERROR)
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft/src/system_bin/tests.rs"]
mod tests;
