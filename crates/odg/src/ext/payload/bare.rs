//! A vocabulary that reads elements in no namespace and no other: the fragments are written bare.

use diacraft_sheetxml::Vocabulary;

/// A vocabulary that reads elements in no namespace and no other: the fragments are written bare.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Bare;

impl Vocabulary for Bare {
    fn reads(self, uri: Option<&str>) -> bool {
        matches!(uri, None | Some(""))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/payload/bare/tests.rs"]
mod tests;
