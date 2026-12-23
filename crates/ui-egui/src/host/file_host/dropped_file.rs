//! A file dropped on the page: where it is in the engine's memory, and where the pointer let it go, in CSS pixels from the page's top left corner (the browser's `clientX` and `clientY`), when the browser says.

use std::path::PathBuf;

/// A file dropped on the page: where it is in the engine's memory, and where the pointer let it go, in CSS pixels from the page's top left corner (the browser's `clientX` and `clientY`), when the browser says.
#[derive(Clone, Debug, PartialEq)]
pub struct DroppedFile {
    pub path: PathBuf,
    pub at: Option<(f32, f32)>,
}

impl From<PathBuf> for DroppedFile {
    /// A drop with no point.
    fn from(path: PathBuf) -> DroppedFile {
        DroppedFile { path, at: None }
    }
}
