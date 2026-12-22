//! The Character tab's Spacing.

/// The Character tab's Spacing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Spacing {
    Normal,
    Expanded,
    Condensed,
}

impl Spacing {
    pub(super) fn of(points: f64) -> Spacing {
        if points > 0.0 {
            Spacing::Expanded
        } else if points < 0.0 {
            Spacing::Condensed
        } else {
            Spacing::Normal
        }
    }
}
