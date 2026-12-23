//! The state a read keeps for fragments: one sheet reader for the whole document, and where its warnings go.

use diacraft_sheetxml::{Caps, SheetReader, Warnings};

use crate::ext::fingerprint::RowDigests;

/// The state a read keeps for fragments: one sheet reader for the whole document, where its warnings go, and the digests of the rows of
/// text formatting that judge DiaCraft's data.
pub(crate) struct ReadState {
    pub sheets: SheetReader,
    pub notes: Warnings,
    pub formats: RowDigests,
}

impl ReadState {
    pub(crate) fn new(caps: Caps) -> ReadState {
        ReadState { sheets: SheetReader::new(caps), notes: Warnings::new(0), formats: RowDigests::default() }
    }
}
