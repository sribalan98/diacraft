//! My Shapes: the stencil files a person keeps for themselves, and the store behind them (to -3).
//!
//! [`MyShapesStore`] lists, reads and writes stencil files by a plain name ([`MyShapesName`]), checked by [`MyShapesName::parse`] before it
//! reaches a path. The desktop store is a folder ([`DesktopStore`], written through `craft-atomic`), the memory store serves tests and every
//! run with no profile ([`MemoryStore`]), and the browser's is `localStorage` (`apps/diacraft-web`). The engine holds the store the program
//! gives its session; the command line and the MCP server open the desktop one by the same rules as the window.
//!
//! [`my_shapes_dir`] is a pure function beside `recent_dir`: no folder with no profile, `<config folder>/My Shapes` where the
//! settings are of the person's choosing, else `DiaCraft/My Shapes` in Documents. The folder is made when a stencil is first saved there. A
//! read never goes past the limit it is given, and a listing looks at a bounded number of entries.

#[cfg(not(target_arch = "wasm32"))]
mod desktop;
#[cfg(not(target_arch = "wasm32"))]
mod folder;
mod kept_in;
mod memory;
mod name;

#[cfg(not(target_arch = "wasm32"))]
pub use desktop::{DesktopStore, MyShapesOptions, MyShapesReport, open_desktop, open_from_env};
#[cfg(not(target_arch = "wasm32"))]
pub use folder::{MyShapesPlace, MyShapesRule, my_shapes_dir};
pub use kept_in::KeptIn;
pub use memory::{MEMORY_FILE_BYTES, MEMORY_FILES, MemoryStore};
pub use name::{DEFAULT_TYPE, FOLDER_NAME, MAX_NAME_BYTES, MyShapesName, NAME_WORDS, NameError, TYPES};

use std::cmp::Ordering;
use std::fmt;

/// The most files of My Shapes any store keeps in its listing.
pub const MAX_LISTED: usize = 4_096;

/// A file of My Shapes, as a listing has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MyShapesFile {
    pub name: MyShapesName,
    /// Its size in bytes.
    pub bytes: u64,
}

/// Why a store would not read or write. Every message is words that name no path of the person's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MyShapesError {
    /// A file is larger than the limit a read was given.
    TooLarge { limit: u64 },
    /// The store would not take the write, in words (a budget that would be passed, a full memory).
    Refused(String),
    /// Anything else the store said, in words.
    Failed(String),
}

/// The files of My Shapes. A call returns at once and changes nothing but the file it names. A write is all of a file or none of it.
pub trait MyShapesStore: Send + Sync {
    /// The files there are, Favorites first and then by name ([`order`]), at most [`MAX_LISTED`].
    ///
    /// # Errors
    /// In words, when the store cannot be looked at.
    fn list(&self) -> Result<Vec<MyShapesFile>, MyShapesError>;

    /// The bytes of the file `name`, `None` when there is none.
    ///
    /// # Errors
    /// [`MyShapesError::TooLarge`] for a file past `limit` bytes, else in words.
    fn read(&self, name: &MyShapesName, limit: u64) -> Result<Option<Vec<u8>>, MyShapesError>;

    /// Writes the file `name`, replacing the one that is there. The folder is made when it is not there.
    ///
    /// # Errors
    /// [`MyShapesError::Refused`] in words when the store would hold more than it may, and nothing is written; else in words.
    fn write(&self, name: &MyShapesName, bytes: &[u8]) -> Result<(), MyShapesError>;

    /// Where the store keeps its files.
    fn kept_in(&self) -> KeptIn;

    /// The folder of the disk the files are in, for a store that is one: the engine judges it by the folders automation may reach. A store in memory or in the browser's storage has none.
    fn folder(&self) -> Option<&std::path::Path> {
        None
    }
}

impl fmt::Display for MyShapesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MyShapesError::TooLarge { limit } => write!(f, "the file is larger than {limit} bytes"),
            MyShapesError::Refused(words) | MyShapesError::Failed(words) => f.write_str(words),
        }
    }
}

impl std::error::Error for MyShapesError {}

/// Whether `file` is the Favorites stencil, of any type.
fn is_favorites(file: &MyShapesFile) -> bool {
    file.name.stem().eq_ignore_ascii_case("favorites")
}

/// Puts `files` in the order My Shapes shows them: Favorites first, then the rest in the order of their names, capitals and small letters alike (a name that differs only in case
/// follows by its exact spelling). Several Favorites go in the order of their types.
pub fn order(files: &mut [MyShapesFile]) {
    files.sort_by(|a, b| match (is_favorites(a), is_favorites(b)) {
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        _ => a.name.as_str().to_lowercase().cmp(&b.name.as_str().to_lowercase()).then_with(|| a.name.as_str().cmp(b.name.as_str())),
    });
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/prefs/src/my_shapes/tests.rs"]
mod tests;
