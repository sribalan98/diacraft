//! What a comparison is asked (`drawing.compare`'s params).

use super::{Kind, MOST_ITEMS};

/// What a comparison is asked (`drawing.compare`'s params).
#[derive(Clone, Debug)]
pub struct Request {
    /// Whether the drawing on view is the newer of the two (the default).
    pub this_is_newer: bool,
    /// The pages of this drawing to compare, by `ID`; `None` is all of them.
    pub pages: Option<Vec<u32>>,
    /// The kinds to keep; `None` is all of them.
    pub kinds: Option<Vec<Kind>>,
    /// Whether a formula that gives the same value is a change (`formula`).
    pub formulas: bool,
    /// The most items to list, 1 to [`MOST_ITEMS`].
    pub limit: usize,
    /// Whether only the positions of an organization chart are compared.
    pub org: bool,
}

impl Default for Request {
    fn default() -> Request {
        Request { this_is_newer: true, pages: None, kinds: None, formulas: false, limit: MOST_ITEMS, org: false }
    }
}
