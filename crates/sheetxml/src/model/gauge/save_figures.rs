//! The figures of a drawing that its save is held to.

use super::{Broken, SaveGrowth};

/// The figures of a drawing that its save is held to (see the `gauge` module). Each is at the least what the save makes, and saturating.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaveFigures {
    /// Bytes the open of the file is charged, at the least as far as the price of each element goes: [`held_bytes_of`](crate::model::weigh::held_bytes_of)'s prices for each place a file says an
    /// object, the characters of the strings, and a formula's parsed nodes. An open is charged some times this, which the guard's factor covers.
    pub charge: u64,
    /// Bytes of the largest XML part.
    pub part_bytes: u64,
    /// Bytes of every XML part.
    pub package_bytes: u64,
    /// XML items of every part.
    pub items: u64,
    /// XML items of the largest page or master part.
    pub part_items: u64,
    /// XML items of the largest top-level shape, with what it holds.
    pub child_items: u64,
    /// XML items of the document part.
    pub document_items: u64,
    /// Bytes of the blobs: the pictures, the themes, the parts of another format and the fill images, each allocation once.
    pub blob_bytes: u64,
    /// How many blobs.
    pub blobs: u64,
    /// The parts of the package besides the blobs: the document part, the pages and the masters.
    pub parts: u64,
    /// A cap of the model the drawing is past, the first the walk met.
    pub broken: Option<Broken>,
}

impl SaveFigures {
    /// The figures of the drawing an edit of this one made, which added `growth`: these, and the growth, with nothing taken away.
    #[must_use]
    pub fn after(&self, growth: &SaveGrowth) -> SaveFigures {
        let add = u64::saturating_add;
        SaveFigures {
            charge: add(self.charge, growth.charge),
            part_bytes: add(self.part_bytes, growth.bytes),
            package_bytes: add(self.package_bytes, growth.bytes),
            items: add(self.items, growth.items),
            part_items: add(self.part_items, growth.items),
            child_items: add(self.child_items, growth.items),
            document_items: add(self.document_items, growth.items),
            blob_bytes: add(self.blob_bytes, growth.blob_bytes),
            blobs: add(self.blobs, growth.blobs),
            parts: growth.parts,
            broken: self.broken.or(growth.broken),
        }
    }
}
