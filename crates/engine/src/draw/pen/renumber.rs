//! The formulas that name a row of a drawn path which takes another number.

use diacraft_doc::{Document, ShapeRef, SheetRef};

use crate::draw::sheet_follow::{Fate, Followed, Remap, follow};
use crate::draw::{Problem, settle};

/// Every formula that names a row of the section `ix` of the shape at `at`, and a connection point the rows carry, names the same row under its new number (`sheet.add_row`'s
/// follow): `moves` holds each row's old and new `IX`. A row that keeps its number is no move, and with no move the drawing is not walked. To be called before the rows are written.
pub(in crate::draw) fn follow_rows(doc: &mut Document, at: &ShapeRef, ix: Option<u32>, moves: &[(u32, u32)]) -> Result<Followed, Problem> {
    let remap = Remap {
        rows_of: Some(ix),
        rows: moves.iter().filter(|(old, new)| old != new).map(|(old, new)| (*old, Fate::To(*new))).collect(),
        ..Remap::new(SheetRef::Shape(at.clone()), "Geometry")
    };
    follow(doc, &remap)
}

/// Works out the page `page` of the edit, where the shape `id` changed, and then each other page that [`follow_rows`] wrote a formula on, as `sheet.add_row` does.
pub(in crate::draw) fn settle_followed(doc: &mut Document, before: &Document, page: u32, id: u32, followed: &Followed) -> Result<(), Problem> {
    settle(doc, before, page, &[id], &[])?;
    for other in followed.pages.iter().copied().filter(|other| *other != page) {
        settle(doc, before, other, &[], &[])?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/pen/renumber/tests.rs"]
mod tests;
