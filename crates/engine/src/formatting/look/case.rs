//! How the letters of a run are shown: the four items of Change Case.

/// The `Style` bit of small capitals.
pub(crate) const SMALL_CAPS_BIT: u32 = 8;

/// How the letters of a run are shown: the four items of Change Case. The first three are the `Case` cell and
/// small capitals are bit 8 of `Style`. The stored text is the same in all four.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// As typed.
    Normal,
    /// Every letter a capital.
    AllCaps,
    /// The first letter of each word a capital.
    InitialCaps,
    /// A lower-case letter drawn as a smaller capital.
    SmallCaps,
}

impl Case {
    /// The words a command takes and gives.
    pub fn word(self) -> &'static str {
        match self {
            Case::Normal => "normal",
            Case::AllCaps => "all_caps",
            Case::InitialCaps => "initial_caps",
            Case::SmallCaps => "small_caps",
        }
    }

    /// From a word, in any case.
    pub fn from_word(word: &str) -> Option<Case> {
        [Case::Normal, Case::AllCaps, Case::InitialCaps, Case::SmallCaps].into_iter().find(|c| c.word().eq_ignore_ascii_case(word))
    }

    /// The number `Case` holds: 0 for small capitals as well, which are a style bit.
    pub fn cell(self) -> u32 {
        match self {
            Case::AllCaps => 1,
            Case::InitialCaps => 2,
            Case::Normal | Case::SmallCaps => 0,
        }
    }

    /// The case a run shows, from its `Case` cell and its `Style` bits: a capital case wins over small capitals, which draw no smaller capital under it.
    #[expect(clippy::cast_possible_truncation, reason = "a case cell is rounded to a whole number")]
    pub fn from_cells(case: f64, style: u32) -> Case {
        match case.round() as i64 {
            1 => Case::AllCaps,
            2 => Case::InitialCaps,
            _ if style & SMALL_CAPS_BIT != 0 => Case::SmallCaps,
            _ => Case::Normal,
        }
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/formatting/look/case/kani_proofs.rs"]
mod kani_proofs;
