//! Test-only reads of a recipe's steps.

use super::Step;

impl Step {
    /// The master the step places, if it places one.
    pub(in crate::previews) fn master(&self) -> Option<&str> {
        match self {
            Step::Drop { master, .. } | Step::Line { master, .. } => Some(master),
            Step::Link { master, .. } => master.as_deref(),
            _ => None,
        }
    }
}
