//! What the selected shapes have in common.

/// What the selected shapes have in common.
pub(super) enum Agree<T> {
    One(T),
    Mixed,
}

impl<T> Agree<T> {
    pub(super) fn shown(&self, text: impl Fn(&T) -> String) -> Option<String> {
        match self {
            Agree::One(v) => Some(text(v)),
            Agree::Mixed => None,
        }
    }
}
