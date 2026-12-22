//! How a stroke's ends and corners are drawn.

/// How a stroke's ends and corners are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    /// Round caps and joins (`LineCap` 0).
    Round,
    /// Flat caps and mitred corners (`LineCap` 1).
    Butt,
    /// Projecting square caps and mitred corners (`LineCap` 2).
    Square,
}

impl Cap {
    /// What `LineCap` holds.
    #[must_use]
    pub fn number(self) -> u8 {
        match self {
            Cap::Round => 0,
            Cap::Butt => 1,
            Cap::Square => 2,
        }
    }

    /// The word the list gives the cap.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Cap::Round => "round",
            Cap::Butt => "butt",
            Cap::Square => "square",
        }
    }
}
