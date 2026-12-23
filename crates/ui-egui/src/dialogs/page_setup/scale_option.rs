//! The Drawing Scale tab's three choices.

/// The Drawing Scale tab's three choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ScaleOption {
    /// No scale (1:1).
    None,
    /// Pre-defined scale: a family and a scale of it.
    Predefined,
    /// Custom scale: a length on paper and the length it stands for.
    Custom,
}

impl ScaleOption {
    /// The word the window reports (`pageSetupScale`'s `choice`).
    pub(super) const fn word(self) -> &'static str {
        match self {
            ScaleOption::None => "none",
            ScaleOption::Predefined => "predefined",
            ScaleOption::Custom => "custom",
        }
    }
}
