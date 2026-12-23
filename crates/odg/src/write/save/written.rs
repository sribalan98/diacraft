//! The result of a save.

use crate::WriteWork;
use crate::index::ShapeIndex;
use crate::write::SaveNote;
use std::fmt;

/// The result of a save.
#[derive(Clone)]
pub struct Written {
    /// The package.
    pub bytes: Vec<u8>,
    /// Where each shape of the model is in the bytes: what the next save maps the model's shapes by. It also holds, for each page this save made or
    /// changed, the model's page as this save had it, which the next save compares the model with (saving the model again, unchanged,
    /// through this index and these bytes is no edit and gives the same bytes), and the checksum of the parts it goes with: an index is refused for
    /// bytes other than those of the save that gave it.
    pub index: ShapeIndex,
    /// What the save said.
    pub notes: Vec<SaveNote>,
    /// Whether the model had changed: an unedited save is the original, copied. It says nothing of the media type: a save as the other kind
    /// ([`WriteOptions::variant`](crate::write::WriteOptions::variant)) of a model that did not change is no edit, and the package it gives is the original's but for the two
    /// statements of the media type.
    pub edited: bool,
    /// What the save cost.
    pub work: WriteWork,
}

impl fmt::Debug for Written {
    /// The size, the notes and the cost, not the package.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Written")
            .field("bytes", &self.bytes.len())
            .field("notes", &self.notes)
            .field("edited", &self.edited)
            .field("work", &self.work)
            .finish()
    }
}
