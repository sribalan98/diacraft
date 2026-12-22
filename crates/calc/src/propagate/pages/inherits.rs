//! What a page's listing is made under: **the master shapes that name something**, by sheet (what an instance inherits), and **which of the sheets no page holds a chain of commits can change**.

use std::collections::HashMap;

use diacraft_doc::SheetRef;

use super::{Named, Unpaged};

/// What a page's listing is made under: **the master shapes that name something**, by sheet (what an instance inherits), and **which of the sheets no page holds a chain of commits can change**
/// The sheets that name `TheDoc!` or `Styles!` are worth listing only when the document's sheet, or a style, holds a formula that reads beyond its own sheet: a cell of a sheet
/// whose formulas read nothing else changes only when a cell of that sheet is written, and a write to the document's sheet or to a style works every page out whole, so a drawing whose document
/// sheet and styles hold constants and formulas of their own cells lists none of the thousands of shapes that read them. The masters are always listed: a page reads a master it holds no instance
/// of through `Masters[..]!`, which no pass over the pages that hold an instance reaches. `None` for the sheets no page holds, whose entries are kept whole.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Inherits {
    pub(super) shapes: HashMap<SheetRef, Named>,
    pub(super) gates: Option<Unpaged>,
}

impl Inherits {
    pub(super) fn is_empty(&self) -> bool {
        self.shapes.is_empty()
    }

    pub(super) fn get(&self, sheet: &SheetRef) -> Option<&Named> {
        self.shapes.get(sheet)
    }
}
