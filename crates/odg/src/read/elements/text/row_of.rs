//! The row the own text of a content element (a paragraph or a span) is on, once it has some, and the element, whose own text says the script type the run's language is read through.

use diacraft_container::xml::El;

/// The row the own text of a content element (a paragraph or a span) is on, once it has some, and the element, whose own text says the script type the run's language is read through.
pub(super) struct RowOf<'t> {
    pub(super) ix: Option<u32>,
    pub(super) el: &'t El,
}

impl<'t> RowOf<'t> {
    pub(super) fn of(el: &'t El) -> RowOf<'t> {
        RowOf { ix: None, el }
    }
}
