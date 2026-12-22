//! One finding of the check as the pane keeps it.

use serde_json::Value;

use super::Key;

/// One finding of the check as the pane keeps it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FindingView {
    pub rule: String,
    pub severity: String,
    pub page: u32,
    pub page_name: String,
    pub shape: Option<u32>,
    pub row: Value,
    pub name: String,
    pub message: String,
    pub fix: String,
}

impl FindingView {
    /// What the item says: the shape's name and its page, or the page's name.
    pub(super) fn label(&self) -> String {
        match self.shape {
            Some(_) => format!("{} ({})", diacraft_engine::shown(&self.name, 40), diacraft_engine::shown(&self.page_name, 24)),
            None => diacraft_engine::shown(&self.name, 40),
        }
    }

    /// Whether `key` names this finding.
    pub(super) fn is(&self, key: &Key) -> bool {
        self.rule == key.rule && self.page == key.page && self.shape == key.shape && self.row == key.row
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/accessibility/finding_view/tests.rs"]
mod tests;
