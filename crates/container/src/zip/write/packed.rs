//! An entry compressed and checksummed apart from an archive, by [`pack`](crate::zip::pack), to be written with [`ArchiveWriter::add_packed`](crate::zip::ArchiveWriter::add_packed).

use crate::zip::read::Method;

use super::PackedBody;

/// An entry compressed and checksummed apart from an archive, by [`pack`](crate::zip::pack), to be written with [`ArchiveWriter::add_packed`](crate::zip::ArchiveWriter::add_packed).
#[derive(Debug)]
pub struct Packed {
    pub(super) body: PackedBody,
    pub(super) crc: u32,
    /// The bytes the entry was packed from.
    pub(super) size: usize,
}

impl Packed {
    /// The method the entry is written with.
    pub fn method(&self) -> Method {
        match self.body {
            PackedBody::Stored => Method::Stored,
            PackedBody::Deflated(_) => Method::Deflated,
        }
    }
}
