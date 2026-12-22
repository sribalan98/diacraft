//! A stream made at the end of a vector that has the room for it (a chunk of a table).

use super::Sink;

/// A stream made at the end of a vector that has the room for it (a chunk of a table).
pub(super) struct Appending<'a>(pub(super) &'a mut Vec<u8>);

impl Sink for Appending<'_> {
    fn put(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
}
