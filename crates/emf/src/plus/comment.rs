//! The EMF+ records of one item (or of the start, a clip, a section), packed into comments as they come: a record that would take the comment past [`MAX_COMMENT_BYTES`] goes on in the next one, with no EMF record between them.

use crate::limits::MAX_COMMENT_BYTES;
use crate::records::{Out, ty};

/// The identifier of a comment that carries EMF+ records: the bytes `EMF+` (MS-EMF §2.3.3.2, MS-EMFPLUS §2.3).
pub(crate) const IDENTIFIER: u32 = 0x2B46_4D45;

/// The bytes of a comment before its records: type, size, data size and the identifier.
pub(crate) const COMMENT_HEAD: usize = 16;

/// The bytes of an EMF+ record before its data: type, flags, size and data size (MS-EMFPLUS §2.3).
pub(crate) const RECORD_HEAD: usize = 12;

/// The EMF+ records of one item (or of the start, a clip, a section), packed into comments as they come: a record that would take the
/// comment past [`MAX_COMMENT_BYTES`] goes on in the next one, with no EMF record between them.
#[derive(Default)]
pub(crate) struct Comment {
    records: Vec<u8>,
}

impl Comment {
    pub(crate) fn new() -> Comment {
        Comment::default()
    }

    /// Adds the record of type `ty`, flags `flags` and data `data`. False when the file is refused (a cap passed).
    pub(crate) fn record(&mut self, out: &mut Out, ty: u16, flags: u16, data: &[u8]) -> bool {
        let Some(size) = data.len().checked_add(RECORD_HEAD).filter(|s| s.is_multiple_of(4)) else {
            // Every record the writer makes is whole words; anything else is a bug, and nothing is written for it.
            return out.ok();
        };
        if size.saturating_add(COMMENT_HEAD) > MAX_COMMENT_BYTES {
            return out.ok();
        }
        if self.records.len().saturating_add(size).saturating_add(COMMENT_HEAD) > MAX_COMMENT_BYTES && !self.flush(out) {
            return false;
        }
        // The reader reads each EMF+ record, and its words, as it reads an EMF record.
        if !out.charge_plus_record(size) {
            return false;
        }
        let (Ok(size32), Ok(data32)) = (u32::try_from(size), u32::try_from(data.len())) else {
            return out.ok();
        };
        self.records.extend_from_slice(&ty.to_le_bytes());
        self.records.extend_from_slice(&flags.to_le_bytes());
        self.records.extend_from_slice(&size32.to_le_bytes());
        self.records.extend_from_slice(&data32.to_le_bytes());
        self.records.extend_from_slice(data);
        out.ok()
    }

    /// Writes the records held as one comment, if there are any. False when the file is refused.
    pub(crate) fn flush(&mut self, out: &mut Out) -> bool {
        if self.records.is_empty() {
            return out.ok();
        }
        let n = self.records.len();
        if let Some(mut r) = out.rec(ty::COMMENT, 8usize.saturating_add(n)) {
            r.u32(u32::try_from(n.saturating_add(4)).unwrap_or(u32::MAX)).u32(IDENTIFIER).bytes(&self.records);
        }
        self.records.clear();
        out.ok()
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/plus/comment/tests.rs"]
mod tests;
