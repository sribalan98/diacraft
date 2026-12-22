//! The elements of a page, ready to be written.

use super::{WriteError, json};
use crate::scene::Element;

/// The elements of a page, ready to be written.
pub struct Scene {
    pub(super) elements: Vec<(Element, json::Written)>,
    pub(super) files: json::Files,
    pub(super) now: i64,
    pub(super) most: usize,
}
impl Scene {
    /// How many elements it has.
    pub fn len(&self) -> usize {
        self.elements.len()
    }
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
    /// The text of a `.excalidraw` file of it on a page of the colour `paper`.
    pub fn file(&self, paper: diacraft_color::Rgba) -> Result<Vec<u8>, WriteError> {
        json::file(self, paper)
    }
    /// The text a copy puts on the clipboard.
    pub fn clipboard(&self) -> Result<Vec<u8>, WriteError> {
        json::clipboard(self)
    }
}
