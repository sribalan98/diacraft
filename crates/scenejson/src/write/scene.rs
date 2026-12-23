//! The elements of a page, ready to be written.

use super::{WriteError, json};
use crate::Limits;
use crate::scene::Element;

/// The elements of a page, ready to be written.
pub struct Scene {
    pub(super) elements: Vec<(Element, json::Written)>,
    pub(super) files: json::Files,
    pub(super) now: i64,
    pub(super) most: usize,
    /// The budgets the reader reads the written text back with.
    pub(super) limits: Limits,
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
        self.read_back(json::file(self, paper)?)
    }
    /// The text a copy puts on the clipboard.
    pub fn clipboard(&self) -> Result<Vec<u8>, WriteError> {
        self.read_back(json::clipboard(self)?)
    }
    /// `text`, when the reader opens it within its budgets: what is written is read back before any of it is given.
    fn read_back(&self, text: Vec<u8>) -> Result<Vec<u8>, WriteError> {
        match crate::read(&text, &self.limits) {
            Ok(_) => Ok(text),
            Err(refusal) => Err(WriteError::read(refusal)),
        }
    }
}
