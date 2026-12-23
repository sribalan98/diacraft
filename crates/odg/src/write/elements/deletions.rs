//! The rows a shape deletes of its master's (`Del`), which no markup says: an outline and a list of connection points are written without them, and the section rides whole in DiaCraft's data, so that the
//! master's row is not there again when the file is read.

use std::borrow::Cow;

use diacraft_doc::Section;

/// Whether the section says a deletion: its own, or a row's.
pub(crate) fn says_a_deletion(section: &Section) -> bool {
    section.del || section.rows.iter().any(|row| row.del)
}

/// The section with the rows that are there: without the deleted ones.
pub(crate) fn rows_left(section: &Section) -> Cow<'_, Section> {
    if !section.rows.iter().any(|row| row.del) {
        return Cow::Borrowed(section);
    }
    let mut left = section.clone();
    left.rows.retain(|row| !row.del);
    Cow::Owned(left)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/deletions/tests.rs"]
mod tests;
