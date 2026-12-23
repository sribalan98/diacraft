//! Where the stack of lines rests in the text block (`VerticalAlign`).

/// Where the stack of lines rests in the text block (`VerticalAlign`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VAlign {
    Top,
    Middle,
    Bottom,
}

impl VAlign {
    pub fn cell(self) -> u32 {
        match self {
            VAlign::Top => 0,
            VAlign::Middle => 1,
            VAlign::Bottom => 2,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            VAlign::Top => "top",
            VAlign::Middle => "middle",
            VAlign::Bottom => "bottom",
        }
    }

    pub fn from_word(word: &str) -> Option<VAlign> {
        [VAlign::Top, VAlign::Middle, VAlign::Bottom].into_iter().find(|a| a.word().eq_ignore_ascii_case(word))
    }

    /// From the number a cell holds: 3 and more is top as well.
    #[expect(clippy::cast_possible_truncation, reason = "a vertical alignment cell is rounded to a whole number")]
    pub fn from_cell(n: f64) -> VAlign {
        match n.round() as i64 {
            1 => VAlign::Middle,
            2 => VAlign::Bottom,
            _ => VAlign::Top,
        }
    }
}
