//! The strip as drawn: its rectangle and its controls, in reading order.

use egui::{Id, Rect};

use super::Reached;

/// The strip as drawn: its rectangle and its controls, in reading order.
pub(super) struct Drawn {
    pub(super) rect: Rect,
    pub(super) controls: Vec<Reached>,
}

impl Drawn {
    /// Where `id` stands among the controls, their arrows counted.
    pub(super) fn position(&self, id: Id) -> Option<usize> {
        self.controls.iter().position(|c| c.id == id || c.arrow == Some(id))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/ribbon/mini_toolbar/drawn/tests.rs"]
mod tests;
