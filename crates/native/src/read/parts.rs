//! The parts of a drawing, asked for one at a time by the decode, and the blobs each names.

use std::borrow::Cow;
use std::cell::RefCell;

use diacraft_container::xml::El;
use diacraft_sheetxml::model::{CodecError, PartSource};

use crate::decoded::blobs_named_bytes;

use super::Package;

/// The parts of a drawing, asked for one at a time by the decode, and the blobs each names. **A page or a master part is given as its bytes**, which the codec reads as a stream of
/// the children of the part's root, one child's tree at a time: the part is never a tree, and the one held is the bytes of the part in hand.
pub(super) struct Parts<'c, 'a> {
    pub(super) package: &'c RefCell<Package<'a>>,
    pub(super) pages: Vec<Option<Vec<u32>>>,
    pub(super) masters: Vec<Option<Vec<u32>>>,
    /// The bytes of the part in hand, let go when the next is asked for.
    pub(super) held: Vec<u8>,
}

impl Parts<'_, '_> {
    /// The part named `name`, inflated: its bytes are kept to be given, and the blob numbers it names are found by a scan of the text, which the part's bytes are dropped after if
    /// they were a text of their own (UTF-16).
    fn one(&mut self, name: &str) -> Result<Option<Vec<u32>>, CodecError> {
        self.held = Vec::new();
        let mut package = self.package.borrow_mut();
        match package.bytes(name) {
            Ok(bytes) => {
                let named = blobs_named_bytes(&bytes);
                self.held = bytes;
                Ok(named)
            }
            Err(e) => Err(package.fail(e, "part")),
        }
    }

    /// What a source that has only bytes says to a request for a tree: never asked, since the bytes are given.
    fn no_tree() -> CodecError {
        CodecError::Malformed { part: "part".to_owned(), why: "a part is read as bytes, not as a tree" }
    }
}

impl PartSource for Parts<'_, '_> {
    type Tree = El;

    fn page(&mut self, _index: usize, _name: &str) -> Result<El, CodecError> {
        Err(Self::no_tree())
    }

    fn master(&mut self, _index: usize, _name: &str) -> Result<El, CodecError> {
        Err(Self::no_tree())
    }

    fn page_bytes(&mut self, _index: usize, name: &str) -> Result<Option<Cow<'_, [u8]>>, CodecError> {
        let named = self.one(name)?;
        self.pages.push(named);
        Ok(Some(Cow::Borrowed(self.held.as_slice())))
    }

    fn master_bytes(&mut self, _index: usize, name: &str) -> Result<Option<Cow<'_, [u8]>>, CodecError> {
        let named = self.one(name)?;
        self.masters.push(named);
        Ok(Some(Cow::Borrowed(self.held.as_slice())))
    }
}
