//! **A file read back beside the drawing it was written from holds the drawing's own shapes wherever they are equal**, page by page: the check of a save then holds the drawing, what the file says otherwise,
//! and one page as it is read, and not a second copy of the drawing.
//!
//! The model that the read gives is the one it would give alone: what is shared is equal in every field and is written alike (`diacraft_sheetxml::model::hold_shapes_once`), so that a file
//! that says something else is found to say it. **Nor does the budget of the read move**: a page is charged for as in any read, so that the check still says that the file is one that opens.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Page, ShapeList, SharedVec};
use diacraft_sheetxml::UnitsMet;
use diacraft_sheetxml::model::{held_bytes_of, hold_shapes_once};

use crate::error::{LimitKind, VsdxError};
use crate::read::reader::{Parsed, Reader};

/// The drawing that the file being read was written from, and what the pages and masters read so far hold beside it.
pub(crate) struct Twin<'p> {
    pages: HashMap<u32, &'p ShapeList>,
    masters: HashMap<u32, &'p ShapeList>,
    /// The bytes the pages and masters read so far hold of their own.
    own: u64,
    /// The most they may ([`crate::WriteOptions::check_room`]).
    most: u64,
}

impl<'p> Twin<'p> {
    /// The shapes of `drawing`, by the `ID` of the page or master: the first of a repeated one, as a document finds it.
    pub(crate) fn of(drawing: &'p Document, most: u64) -> Twin<'p> {
        Twin {
            pages: drawing.pages.iter().rev().map(|page| (page.id, &page.shapes)).collect(),
            masters: drawing.masters.iter().rev().map(|master| (master.id, &master.shapes)).collect(),
            own: 0,
            most,
        }
    }
}

impl Reader<'_> {
    /// Puts the drawing's own shapes in the place of the equal ones of `parsed`, the part of the page or master `id` just read, whose units the reader has met since `since`. A read with no drawing
    /// beside it is left as it is.
    ///
    /// # Errors
    /// What the pages and masters read hold beside the drawing is more than there is room for.
    pub(super) fn hold_the_drawings(&mut self, parsed: &mut Parsed, is_master: bool, id: u32, since: UnitsMet) -> Result<(), VsdxError> {
        let Some(twin) = &mut self.twin else { return Ok(()) };
        let of_drawing = if is_master { &twin.masters } else { &twin.pages };
        let Some(&held) = of_drawing.get(&id) else {
            twin.own = twin.own.saturating_add(beside(&parsed.shapes, &SharedVec::new(), twin.most));
            return within(twin.own, twin.most);
        };
        let twins = hold_shapes_once(&mut parsed.shapes, held);
        self.sheets.hold_twins(since, &twins);
        twin.own = twin.own.saturating_add(beside(&parsed.shapes, held, twin.most));
        within(twin.own, twin.most)
    }
}

/// The bytes that `read` holds beside `held`. (Not counted, and nothing, when there is no limit to hold it to.)
fn beside(read: &ShapeList, held: &ShapeList, most: u64) -> u64 {
    if most == u64::MAX || read.is_same_list_as(held) {
        return 0;
    }
    let (read, held) = (page_of(read), page_of(held));
    held_bytes_of([&held, &read], u64::MAX).saturating_sub(held_bytes_of([&held], u64::MAX))
}

/// A document of one page that holds `shapes`, for a count of what they hold.
fn page_of(shapes: &ShapeList) -> Document {
    let mut page = Page::new(0, "");
    page.shapes = shapes.clone();
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page));
    doc
}

fn within(own: u64, most: u64) -> Result<(), VsdxError> {
    if own <= most { Ok(()) } else { Err(VsdxError::Limit { kind: LimitKind::Memory, max: most }) }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/read/twin/tests.rs"]
mod tests;
