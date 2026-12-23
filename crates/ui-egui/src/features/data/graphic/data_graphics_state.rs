//! What the window keeps of the gallery.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use egui::TextureHandle;

use super::budget::Budget;
use super::{Listing, Made};

/// What the window keeps of the gallery.
#[derive(Default)]
pub(crate) struct DataGraphicsState {
    /// The pictures of the designs' tiles, by style and by the pixels across they were drawn at.
    pub(super) pictures: HashMap<(&'static str, u32), TextureHandle>,
    /// The pictures of the styles' tiles, by type, style and pixels.
    pub(super) styles: HashMap<(&'static str, &'static str, u32), Made>,
    /// The pictures of the data graphics' tiles, by name, definition and pixels.
    pub(super) graphics: HashMap<(String, String, u32), Made>,
    /// The pictures made in this frame.
    pub(super) budget: Budget,
    /// The drawing's data graphics and the shapes that have them, read again when the drawing, its revision or the page changes.
    pub(super) listed: RefCell<Option<(Key3, Arc<Listing>)>>,
    /// The data graphic whose tile menu is open.
    pub(super) picked: Option<String>,
    /// The Rename Data Graphic dialog (`features/data/graphic_rename.rs`).
    pub(crate) renaming: Option<crate::features::data::graphic_rename::RenameDialog>,
    /// The data graphic a Yes or No question is about to delete, and how many shapes have it.
    pub(crate) asking_delete: Option<(String, usize)>,
}

/// What a listing was read for: the drawing, its revision and the page.
pub(super) type Key3 = (u64, u64, u32);

impl std::fmt::Debug for DataGraphicsState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataGraphicsState")
            .field("designs", &self.pictures.len())
            .field("styles", &self.styles.len())
            .field("graphics", &self.graphics.len())
            .field("picked", &self.picked)
            .finish()
    }
}
