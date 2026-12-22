//! The order in which the kept nodes of a shape or a style came: those of the element itself (`S`) and those of its sheet (`H`), in the order of the file.

/// The order in which the kept nodes of a shape or a style came: those of the element itself (`S`) and those of its sheet (`H`), in the order of the file. The two lists are placed by the
/// number of typed children each node followed, and a node of each that followed the same number was before or after the other: this says which.
#[derive(Default)]
pub(crate) struct KeptOrder {
    order: String,
    seen: (usize, usize),
}

impl KeptOrder {
    /// Notes what the two lists hold now: what grew since the last call came, in this order.
    pub(crate) fn note(&mut self, element: usize, sheet: usize) {
        for _ in self.seen.0..element {
            self.order.push('S');
        }
        for _ in self.seen.1..sheet {
            self.order.push('H');
        }
        self.seen = (element, sheet);
    }

    /// The order, when both lists hold nodes and so can interleave.
    pub(super) fn interleaved(self) -> Option<String> {
        (self.seen.0 > 0 && self.seen.1 > 0).then_some(self.order)
    }
}
