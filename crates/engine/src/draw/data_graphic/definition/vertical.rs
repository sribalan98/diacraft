//! Where an item stands up and down a shape: the value of each is its number, from below the shape to above it.

/// Where an item stands up and down a shape: the value of each is its number, from below the shape to above it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vertical {
    Below,
    BottomEdge,
    Bottom,
    Middle,
    Top,
    TopEdge,
    Above,
}

impl Vertical {
    /// In the order of their values, 0 to 6.
    pub const ALL: [Vertical; 7] =
        [Vertical::Below, Vertical::BottomEdge, Vertical::Bottom, Vertical::Middle, Vertical::Top, Vertical::TopEdge, Vertical::Above];

    pub fn value(self) -> u8 {
        match self {
            Vertical::Below => 0,
            Vertical::BottomEdge => 1,
            Vertical::Bottom => 2,
            Vertical::Middle => 3,
            Vertical::Top => 4,
            Vertical::TopEdge => 5,
            Vertical::Above => 6,
        }
    }

    pub fn from_value(n: u64) -> Option<Vertical> {
        Vertical::ALL.into_iter().find(|v| u64::from(v.value()) == n)
    }

    pub fn word(self) -> &'static str {
        match self {
            Vertical::Below => "below",
            Vertical::BottomEdge => "bottom_edge",
            Vertical::Bottom => "bottom",
            Vertical::Middle => "middle",
            Vertical::Top => "top",
            Vertical::TopEdge => "top_edge",
            Vertical::Above => "above",
        }
    }

    pub fn caption(self) -> &'static str {
        match self {
            Vertical::Below => "Below Shape",
            Vertical::BottomEdge => "Bottom Edge",
            Vertical::Bottom => "Bottom",
            Vertical::Middle => "Middle",
            Vertical::Top => "Top",
            Vertical::TopEdge => "Top Edge",
            Vertical::Above => "Above Shape",
        }
    }

    pub fn parse(word: &str) -> Option<Vertical> {
        Vertical::ALL.into_iter().find(|v| v.word() == word)
    }
}
