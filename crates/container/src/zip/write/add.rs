//! An entry to write with [`ArchiveWriter::add_many`](crate::zip::ArchiveWriter::add_many).

use super::Pack;

/// What a compressor holds of its own while it works, besides its output: its tables, half a mebibyte, counted at the most of what the backend holds.
const COMPRESSOR_BYTES: usize = 512 * 1024;

/// An entry to write with [`ArchiveWriter::add_many`](crate::zip::ArchiveWriter::add_many).
#[derive(Clone, Copy, Debug)]
pub struct Add<'a> {
    /// The name, as for [`ArchiveWriter::add`](crate::zip::ArchiveWriter::add).
    pub name: &'a str,
    pub data: &'a [u8],
    pub how: Pack,
}

impl Add<'_> {
    /// The bytes that the compression of this entry may hold while it is in flight, charged before it is given to a worker: none for an entry that is stored (its checksum is all
    /// that is made), else the entry's size and an eighth (what the output buffer grows to at the most besides a stream that does not shrink) and [`COMPRESSOR_BYTES`] for the compressor's own tables.
    pub(super) fn charge(&self) -> usize {
        match self.how {
            Pack::Stored => 0,
            _ => self.data.len().saturating_add(self.data.len() / 8).saturating_add(COMPRESSOR_BYTES),
        }
    }
}
