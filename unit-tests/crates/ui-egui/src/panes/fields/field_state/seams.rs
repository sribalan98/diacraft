//! What the field tests ask that reaches the fields' own state, behind the `test-support` feature: how many fields hold an edit.

use super::FieldState;

impl FieldState {
    /// How many fields hold an edit that is not finished. For tests.
    pub fn open_edits(&self) -> usize {
        self.edits.len()
    }
}
