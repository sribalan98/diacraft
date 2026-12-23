//! What a read holds of the shapes of the pages: whether it keeps them, how many it holds at once, and what of its charges is let go of with them.
//!
//! A read that makes a model keeps every shape. The read of a file's package data ([`package_data`](super::package_data)) keeps none: what an element of a page or of a master page made is let go of
//! before the next element is read. In both, the items each such element cost are measured, less what the read holds for the elements after it (the caches of [`Shared`](super::elements::shapes::Shared),
//! the parsed formulas, a conversion of a style, what is made once of a row with long texts), so that an ordinary read says what the other one would hold of the same file ([`crate::ReadCost::package_data_bytes`]).

use super::{ITEM_BYTES, Reader};

/// What a read holds of the shapes (see the module documentation).
#[derive(Default)]
pub(super) struct ShapesHeld {
    /// A shape is let go of once the element of the page it came with has been read.
    none_kept: bool,
    /// The shapes held at present.
    now: u64,
    /// The items held for the shapes read after the one that needed them first, but for the parsed formulas ([`Forms::kept_bytes`](super::values::cells::Forms::kept_bytes)).
    for_later: u64,
}

/// Where the counts stand before a child element of a page is read.
#[derive(Clone, Copy)]
pub(in crate::read) struct ChildStart {
    charged: u64,
    for_later: u64,
    formula_bytes: usize,
    held: u64,
}

impl Reader<'_> {
    /// Makes the read let go of each shape once the element of the page it came with has been read.
    pub(super) fn keep_no_shapes(&mut self) {
        self.shapes.none_kept = true;
    }

    /// Whether the shapes read go into the model.
    pub(crate) fn keeps_shapes(&self) -> bool {
        !self.shapes.none_kept
    }

    /// A shape has been made, and is held until its element is let go of.
    pub(in crate::read) fn holds_shape(&mut self) {
        self.shapes.now = self.shapes.now.saturating_add(1);
        self.report.work.most_shapes_held = self.report.work.most_shapes_held.max(self.shapes.now);
    }

    /// What `items` pay for is held for the shapes read after this one, and not let go of with it. More than what is held may be said, and never less.
    pub(in crate::read) fn holds_for_later(&mut self, items: usize) {
        self.shapes.for_later = self.shapes.for_later.saturating_add(items as u64);
    }

    /// The counts before a child element of a page is read, for [`Reader::child_done`].
    pub(in crate::read) fn child_start(&self) -> ChildStart {
        ChildStart { charged: self.charged(), for_later: self.shapes.for_later, formula_bytes: self.forms.kept_bytes(), held: self.shapes.now }
    }

    /// The child element of a page begun at `start` has been read: what it cost is let go of with it, but for what is held for later. A read that keeps the shapes counts the same.
    pub(in crate::read) fn child_done(&mut self, start: ChildStart) {
        let formulas = self.forms.kept_bytes().saturating_sub(start.formula_bytes).div_ceil(ITEM_BYTES);
        let for_later = self.shapes.for_later.saturating_sub(start.for_later).saturating_add(formulas as u64);
        let let_go = self.charged().saturating_sub(start.charged).saturating_sub(for_later);
        let work = &mut self.report.work;
        work.shape_items = work.shape_items.saturating_add(let_go);
        work.largest_shape_items = work.largest_shape_items.max(let_go);
        if self.shapes.none_kept {
            self.shapes.now = start.held;
        }
    }

    /// The items taken so far, with those of the formulas parsed since the last charge.
    fn charged(&self) -> u64 {
        self.report.work.items.saturating_add(self.forms.unpaid().div_ceil(ITEM_BYTES) as u64)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/read/shapes_held/tests.rs"]
mod tests;
