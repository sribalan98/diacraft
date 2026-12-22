//! A source, and the cell found there.

use super::Source;
use crate::sheet::cell::Cell;

/// A source, and the cell found there.
#[derive(Clone, Debug, PartialEq)]
pub struct Located<'a> {
    pub source: Source,
    /// The cell itself; `None` when the source is [`Source::Default`].
    pub cell: Option<&'a Cell>,
}

impl Located<'_> {
    pub(super) fn nowhere() -> Self {
        Located { source: Source::Default, cell: None }
    }
}
