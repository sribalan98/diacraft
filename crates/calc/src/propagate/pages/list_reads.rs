//! What a formula reads of the list of pages, with no name of a page in its text: **the names of the pages** (`PAGENAME`, `BKGPAGENAME`) and **their order** (`PAGENUMBER`, `PAGECOUNT`, and `BKGPAGENAME`, which reads which background a page shows).

use diacraft_formula::Call;

/// The calls that read the names of the pages (`BKGPAGENAME`: the name of the background page a page shows).
const NAME_FUNCTIONS: [&str; 2] = ["PAGENAME", "BKGPAGENAME"];

/// The calls that read the order of the pages, their count, which are backgrounds and which background a page shows.
const ORDER_FUNCTIONS: [&str; 3] = ["PAGENUMBER", "PAGECOUNT", "BKGPAGENAME"];

/// What a formula reads of the list of pages, with no name of a page in its text: **the names of the pages** (`PAGENAME`, `BKGPAGENAME`) and **their order** (`PAGENUMBER`, `PAGECOUNT`, and
/// `BKGPAGENAME`, which reads which background a page shows). A page that is only renamed gives another reading to the names and to no order, so a formula that reads only the order is not worked out for it, and the
/// value it holds (a file's own cached value) is kept; a page added, taken away, moved or made a background changes both, as it always did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ListReads {
    pub(crate) names: bool,
    pub(crate) order: bool,
}

impl ListReads {
    /// Whether a formula reads the list at all.
    pub(super) fn any(self) -> bool {
        self.names || self.order
    }

    /// What this and `other` read together.
    pub(super) fn or(self, other: ListReads) -> ListReads {
        ListReads { names: self.names || other.names, order: self.order || other.order }
    }

    /// What a call reads, by its name.
    pub(super) fn of(call: &Call) -> ListReads {
        ListReads { names: NAME_FUNCTIONS.iter().any(|f| call.is(f)), order: ORDER_FUNCTIONS.iter().any(|f| call.is(f)) }
    }

    /// Whether a change to the list, `changed` (what it gave another reading), gave a formula that reads `self` another reading.
    pub(super) fn is_changed_by(self, changed: ListReads) -> bool {
        (self.names && changed.names) || (self.order && changed.order)
    }
}
