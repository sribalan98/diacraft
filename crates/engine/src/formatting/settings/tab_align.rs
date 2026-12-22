//! How text sits on a tab stop (`Alignment<j>`).

/// How text sits on a tab stop (`Alignment<j>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabAlign {
    Left,
    Center,
    Right,
    Decimal,
}

impl TabAlign {
    pub const ALL: [TabAlign; 4] = [TabAlign::Left, TabAlign::Center, TabAlign::Right, TabAlign::Decimal];

    pub fn from_word(word: &str) -> Option<TabAlign> {
        TabAlign::ALL.into_iter().find(|a| a.word().eq_ignore_ascii_case(word.trim()))
    }

    pub fn word(self) -> &'static str {
        match self {
            TabAlign::Left => "left",
            TabAlign::Center => "center",
            TabAlign::Right => "right",
            TabAlign::Decimal => "decimal",
        }
    }

    /// The number `Alignment<j>` holds.
    pub fn cell(self) -> u32 {
        match self {
            TabAlign::Left => 0,
            TabAlign::Center => 1,
            TabAlign::Right => 2,
            TabAlign::Decimal => 3,
        }
    }

    /// What an `Alignment<j>` holds: 0 left, 1 centred, 2 right, and 3 and above decimal.
    #[expect(clippy::cast_possible_truncation, reason = "a tab alignment cell is rounded to a whole number")]
    pub fn from_cell(n: f64) -> TabAlign {
        match n.round() as i64 {
            1 => TabAlign::Center,
            2 => TabAlign::Right,
            n if n >= 3 => TabAlign::Decimal,
            _ => TabAlign::Left,
        }
    }
}
