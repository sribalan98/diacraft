//! The state a read keeps for fragments: one sheet reader for the whole document, and where its warnings go.

use diacraft_sheetxml::{Caps, SheetReader, Warnings};

/// The state a read keeps for fragments: one sheet reader for the whole document, and where its warnings go.
pub(crate) struct ReadState {
    pub sheets: SheetReader,
    pub notes: Warnings,
}

impl ReadState {
    pub(crate) fn new(caps: Caps) -> ReadState {
        ReadState { sheets: SheetReader::new(caps), notes: Warnings::new(0) }
    }
}
