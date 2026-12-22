//! How a container follows its members' boxes.

/// How a container follows its members' boxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resize {
    /// It stays the size it is.
    None,
    /// It grows to hold a member that needs more room, and never shrinks.
    Expand,
    /// It is always the size that just holds its members.
    Fit,
}

impl Resize {
    pub fn number(self) -> u8 {
        match self {
            Resize::None => 0,
            Resize::Expand => 1,
            Resize::Fit => 2,
        }
    }

    pub fn from_number(n: f64) -> Resize {
        if (n - 0.0).abs() < 0.5 {
            Resize::None
        } else if (n - 2.0).abs() < 0.5 {
            Resize::Fit
        } else {
            Resize::Expand
        }
    }

    /// The word programs use: `none`, `expand`, `fit`.
    pub fn word(self) -> &'static str {
        match self {
            Resize::None => "none",
            Resize::Expand => "expand",
            Resize::Fit => "fit",
        }
    }

    pub fn from_word(word: &str) -> Option<Resize> {
        [Resize::None, Resize::Expand, Resize::Fit].into_iter().find(|r| r.word() == word)
    }
}
