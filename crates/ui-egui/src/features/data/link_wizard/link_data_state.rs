//! The wizard and the question, while they are open.

use super::{Question, Wizard};

/// The wizard and the question, while they are open.
#[derive(Default)]
pub(crate) struct LinkDataState {
    pub(super) wizard: Option<Wizard>,
    pub(super) question: Option<Question>,
}

impl LinkDataState {
    /// Whether the wizard or the question is on the screen.
    pub(crate) fn is_open(&self) -> bool {
        self.wizard.is_some() || self.question.is_some()
    }
}
