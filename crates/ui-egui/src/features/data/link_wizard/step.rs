//! A page of the wizard.

/// A page of the wizard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    /// Which shapes to look at.
    Shapes,
    /// Which column equals which field.
    Pairs,
}

impl Step {
    pub(super) fn name(self) -> &'static str {
        match self {
            Step::Shapes => "shapes",
            Step::Pairs => "pairs",
        }
    }
}
