//! The fields of a local header and of a central row that this writer writes.

/// The fields of a local header and of a central row that this writer writes.
pub(super) struct Header<'n> {
    pub(super) made_by: u16,
    pub(super) needed: u16,
    pub(super) flags: u16,
    pub(super) method: u16,
    pub(super) time: u16,
    pub(super) date: u16,
    pub(super) crc: u32,
    pub(super) compressed: u32,
    pub(super) size: u32,
    pub(super) name: &'n [u8],
    pub(super) internal: u16,
    pub(super) external: u32,
    /// The local header's extra field, the row's, and the row's comment: none for an entry this writer makes.
    pub(super) local_extra: &'n [u8],
    pub(super) central_extra: &'n [u8],
    pub(super) comment: &'n [u8],
}

impl Header<'_> {
    /// Whether every variable field fits its 16-bit length, and the row the 65,535 bytes a row may take: what this
    /// crate's reader takes back.
    pub(super) fn fits(&self) -> bool {
        let short = |part: &[u8]| u16::try_from(part.len()).is_ok();
        let row = 46usize.saturating_add(self.name.len()).saturating_add(self.central_extra.len()).saturating_add(self.comment.len());
        short(self.name) && short(self.local_extra) && short(self.central_extra) && short(self.comment) && row <= 65_535
    }

    /// The local header (APPNOTE 4.3.7). The lengths were checked by [`Header::fits`] before the entry was written.
    pub(super) fn local(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        out.extend_from_slice(&self.needed.to_le_bytes());
        out.extend_from_slice(&self.flags.to_le_bytes());
        out.extend_from_slice(&self.method.to_le_bytes());
        out.extend_from_slice(&self.time.to_le_bytes());
        out.extend_from_slice(&self.date.to_le_bytes());
        out.extend_from_slice(&self.crc.to_le_bytes());
        out.extend_from_slice(&self.compressed.to_le_bytes());
        out.extend_from_slice(&self.size.to_le_bytes());
        out.extend_from_slice(&(self.name.len() as u16).to_le_bytes());
        out.extend_from_slice(&(self.local_extra.len() as u16).to_le_bytes());
        out.extend_from_slice(self.name);
        out.extend_from_slice(self.local_extra);
    }

    /// The central row (APPNOTE 4.3.12) for a local header at `offset`.
    pub(super) fn central(&self, offset: u32) -> Vec<u8> {
        let mut out = Vec::with_capacity(46 + self.name.len() + self.central_extra.len() + self.comment.len());
        out.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        out.extend_from_slice(&self.made_by.to_le_bytes());
        out.extend_from_slice(&self.needed.to_le_bytes());
        out.extend_from_slice(&self.flags.to_le_bytes());
        out.extend_from_slice(&self.method.to_le_bytes());
        out.extend_from_slice(&self.time.to_le_bytes());
        out.extend_from_slice(&self.date.to_le_bytes());
        out.extend_from_slice(&self.crc.to_le_bytes());
        out.extend_from_slice(&self.compressed.to_le_bytes());
        out.extend_from_slice(&self.size.to_le_bytes());
        out.extend_from_slice(&(self.name.len() as u16).to_le_bytes());
        out.extend_from_slice(&(self.central_extra.len() as u16).to_le_bytes());
        out.extend_from_slice(&(self.comment.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // disk
        out.extend_from_slice(&self.internal.to_le_bytes());
        out.extend_from_slice(&self.external.to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        out.extend_from_slice(self.name);
        out.extend_from_slice(self.central_extra);
        out.extend_from_slice(self.comment);
        out
    }
}
