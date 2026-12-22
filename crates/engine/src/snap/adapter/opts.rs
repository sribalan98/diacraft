//! How a query is asked beyond the subject.

use craft_snap as cs;

use super::super::Nudge;
use super::OutlineMode;

/// How a query is asked beyond the subject.
#[derive(Clone, Copy)]
pub(super) struct Opts {
    pub(super) constraint: cs::Constraint,
    pub(super) outline: OutlineMode,
    pub(super) nudge: Option<Nudge>,
}

impl Opts {
    pub(super) fn new() -> Opts {
        Opts { constraint: cs::Constraint::None, outline: OutlineMode::Normal, nudge: None }
    }
}
