//! Readers of the check after a save for the tests.

use super::Outcome;

impl Outcome {
    /// Whether the check found nothing to say: it finished, nothing differs, and no content is written as values.
    pub fn is_clean(&self) -> bool {
        matches!(self, Outcome::Checked(checked) if checked.classes.is_empty() && !checked.as_values)
    }
}
