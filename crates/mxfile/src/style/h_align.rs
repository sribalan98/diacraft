//! A place across a box.

/// A place across a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HAlign {
    /// `left`.
    Left,
    /// `center`.
    Center,
    /// `right`.
    Right,
}

impl HAlign {
    pub(super) fn of(word: Option<&str>, default: HAlign) -> HAlign {
        match word {
            Some("left") => HAlign::Left,
            Some("center") => HAlign::Center,
            Some("right") => HAlign::Right,
            _ => default,
        }
    }
}
