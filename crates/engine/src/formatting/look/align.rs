//! How a paragraph's lines sit between the margins (`HorzAlign`).

/// How a paragraph's lines sit between the margins (`HorzAlign`). **Distributed** is 4 (`ParagraphDistributed`; the Text dialog's Alignment list has it, and no ribbon button does):
/// it justifies the last line too, where Justify leaves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
    Justify,
    Distributed,
}

impl Align {
    /// The number `HorzAlign` holds.
    pub fn cell(self) -> u32 {
        match self {
            Align::Left => 0,
            Align::Center => 1,
            Align::Right => 2,
            Align::Justify => 3,
            Align::Distributed => 4,
        }
    }

    /// The word a command takes and gives.
    pub fn word(self) -> &'static str {
        match self {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
            Align::Justify => "justify",
            Align::Distributed => "distributed",
        }
    }

    /// From a word, in any case.
    pub fn from_word(word: &str) -> Option<Align> {
        [Align::Left, Align::Center, Align::Right, Align::Justify, Align::Distributed].into_iter().find(|a| a.word().eq_ignore_ascii_case(word))
    }

    /// From the number a cell holds: 3 justifies and 4 distributes (as the text layout reads them); a number past the list reads as left.
    #[expect(clippy::cast_possible_truncation, reason = "an alignment cell is rounded to a whole number")]
    pub fn from_cell(n: f64) -> Align {
        match n.round() as i64 {
            1 => Align::Center,
            2 => Align::Right,
            3 => Align::Justify,
            4 => Align::Distributed,
            _ => Align::Left,
        }
    }
}
