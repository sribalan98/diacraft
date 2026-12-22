//! The parts of a document that a caller already holds, as references: what [`decode`](crate::model::decode::decode) and [`check_decodes`](crate::model::decode::check_decodes) give [`decode_from`](crate::model::decode::decode_from).

use diacraft_container::xml::El;

use super::super::{CodecError, PartSource};

/// The parts of a document that a caller already holds, as references: what [`decode`](crate::model::decode::decode) and [`check_decodes`](crate::model::decode::check_decodes) give [`decode_from`](crate::model::decode::decode_from).
pub(super) struct Slices<'a> {
    pub(super) pages: &'a [&'a El],
    pub(super) masters: &'a [&'a El],
}

impl<'a> PartSource for Slices<'a> {
    type Tree = &'a El;

    fn page(&mut self, index: usize, _name: &str) -> Result<&'a El, CodecError> {
        self.pages.get(index).copied().ok_or_else(|| CodecError::malformed("document", "the lists name other parts than were given"))
    }

    fn master(&mut self, index: usize, _name: &str) -> Result<&'a El, CodecError> {
        self.masters.get(index).copied().ok_or_else(|| CodecError::malformed("document", "the lists name other parts than were given"))
    }

    fn counts(&self) -> Option<(usize, usize)> {
        Some((self.pages.len(), self.masters.len()))
    }
}
