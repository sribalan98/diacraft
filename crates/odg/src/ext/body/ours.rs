//! The vocabulary of the document file: elements of DiaCraft's namespace.

/// The vocabulary of the document file: elements of DiaCraft's namespace.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Ours;

impl diacraft_sheetxml::Vocabulary for Ours {
    fn reads(self, uri: Option<&str>) -> bool {
        uri == Some(diacraft_doc::DIACRAFT_URN)
    }
}
