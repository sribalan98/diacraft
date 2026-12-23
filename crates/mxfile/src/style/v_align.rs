//! A place down a box.

/// A place down a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VAlign {
    /// `top`.
    Top,
    /// `middle`.
    Middle,
    /// `bottom`.
    Bottom,
}

impl VAlign {
    pub(super) fn of(word: Option<&str>, default: VAlign) -> VAlign {
        match word {
            Some("top") => VAlign::Top,
            Some("middle") => VAlign::Middle,
            Some("bottom") => VAlign::Bottom,
            _ => default,
        }
    }
}
