//! Reads the locks of many shapes of one document, for a walk outside this module (`formatting`'s walk of a group's members).

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::{Lock, is_on};
use crate::draw::read::Reader;

/// Reads the locks of many shapes of one document, for a walk outside this module (`formatting`'s walk of a group's members).
pub(crate) struct LockReader<'a> {
    reader: Reader<'a>,
}

impl<'a> LockReader<'a> {
    pub(crate) fn new(doc: &'a Document) -> LockReader<'a> {
        LockReader { reader: Reader::new(doc) }
    }

    /// Whether `lock` is on for the shape at `at` ([`is_on`]).
    pub(crate) fn on(&self, at: &ShapeRef, lock: Lock) -> bool {
        is_on(&self.reader, &SheetRef::Shape(at.clone()), lock)
    }
}
