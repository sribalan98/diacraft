//! Where an item stands across a shape: the value of each is its number.

/// Where an item stands across a shape: the value of each is its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Horizontal {
    FarLeft,
    LeftEdge,
    Left,
    Center,
    Right,
    RightEdge,
    FarRight,
}

impl Horizontal {
    /// In the order of their values, 0 to 6.
    pub const ALL: [Horizontal; 7] = [
        Horizontal::FarLeft,
        Horizontal::LeftEdge,
        Horizontal::Left,
        Horizontal::Center,
        Horizontal::Right,
        Horizontal::RightEdge,
        Horizontal::FarRight,
    ];

    pub fn value(self) -> u8 {
        match self {
            Horizontal::FarLeft => 0,
            Horizontal::LeftEdge => 1,
            Horizontal::Left => 2,
            Horizontal::Center => 3,
            Horizontal::Right => 4,
            Horizontal::RightEdge => 5,
            Horizontal::FarRight => 6,
        }
    }

    pub fn from_value(n: u64) -> Option<Horizontal> {
        Horizontal::ALL.into_iter().find(|h| u64::from(h.value()) == n)
    }

    pub fn word(self) -> &'static str {
        match self {
            Horizontal::FarLeft => "far_left",
            Horizontal::LeftEdge => "left_edge",
            Horizontal::Left => "left",
            Horizontal::Center => "center",
            Horizontal::Right => "right",
            Horizontal::RightEdge => "right_edge",
            Horizontal::FarRight => "far_right",
        }
    }

    pub fn caption(self) -> &'static str {
        match self {
            Horizontal::FarLeft => "Far Left",
            Horizontal::LeftEdge => "Left Edge",
            Horizontal::Left => "Left",
            Horizontal::Center => "Center",
            Horizontal::Right => "Right",
            Horizontal::RightEdge => "Right Edge",
            Horizontal::FarRight => "Far Right",
        }
    }

    pub fn parse(word: &str) -> Option<Horizontal> {
        Horizontal::ALL.into_iter().find(|h| h.word() == word)
    }
}
