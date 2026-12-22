//! The notes of an element, joined by a line end.

use diacraft_container::xml::El;

use crate::text::Gathered;

/// The notes of an element, joined by a line end.
pub(crate) struct Documentation {
    pub(super) gathered: Gathered,
    is_first: bool,
}

impl Documentation {
    pub(super) fn new() -> Documentation {
        Documentation { gathered: Gathered::new(), is_first: true }
    }

    pub(super) fn add(&mut self, el: &El) {
        if !self.is_first {
            self.gathered.push("\n");
        }
        self.is_first = false;
        self.gathered.push_text_of(el);
    }
}
