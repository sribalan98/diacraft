//! The one fix an issue offers (`process.issues`' `fix`).

use serde_json::Value;

/// The one fix an issue offers (`process.issues`' `fix`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FixView {
    pub action: String,
    pub command: String,
    pub params: Value,
}

impl FixView {
    /// The button's words.
    pub(super) fn words(&self) -> &'static str {
        match self.action.as_str() {
            "delete_connector" => "Delete Connector",
            "select_both" => "Select Both",
            _ => "Fix",
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/issues/fix_view/tests.rs"]
mod tests;
