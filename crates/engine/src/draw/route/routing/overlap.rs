//! Which nearby connectors are laid over each other: `LineAdjustTo`, the tab's Overlap.

use super::whole;

/// Which nearby connectors are laid over each other: `LineAdjustTo`, the tab's Overlap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlap {
    /// 0: what the routing style says.
    ByStyle,
    /// 1: any that run close.
    All,
    /// 2: none.
    NoLines,
    /// 3: those with a shape in common.
    Related,
}

impl Overlap {
    pub const fn code(self) -> u8 {
        match self {
            Overlap::ByStyle => 0,
            Overlap::All => 1,
            Overlap::NoLines => 2,
            Overlap::Related => 3,
        }
    }

    pub const fn word(self) -> &'static str {
        match self {
            Overlap::ByStyle => "by_style",
            Overlap::All => "all",
            Overlap::NoLines => "none",
            Overlap::Related => "related",
        }
    }

    /// What a cell says: a number outside 0 to 3 reads as the root's 0.
    pub fn of(code: f64) -> Overlap {
        match whole(code) {
            Some(1) => Overlap::All,
            Some(2) => Overlap::NoLines,
            Some(3) => Overlap::Related,
            _ => Overlap::ByStyle,
        }
    }
}
