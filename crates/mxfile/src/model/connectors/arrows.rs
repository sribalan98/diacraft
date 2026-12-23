//! Line ends (S-R29): the mark at each end of a connector as the numbered line end the model draws, filled or hollow,
//! and the size class that makes the mark as long as draw.io's.
//!
//! `startArrow` and `endArrow` name a mark; `startFill` and `endFill` say whether a closed one is filled (they do, by default). A name that is not in the table, and `none`, is no mark, as in
//! draw.io, where a name it does not register draws nothing. **A mark the model has no such shape for** (a filled diamond, whose model code is hollow only; a dash, a cross and the other
//! marks that are given the nearest) is counted: one `drawio_arrow_approximated` for each end that shows one.
//!
//! The size: draw.io's triangle heads are `size + width` px long, and the model's triangle mark is twice a base long, the base being its size class's plus the line's weight, so the
//! base that is wanted is `0.005 * (size + width) - 0.01 * width` inches, and the class is the one whose base is nearest, a tie going to the smaller class. The functions are total on every
//! float: a size or a width that is no number reads as its default (6 px and 1 px), so that the class of any input is one of the six.

/// The bases of the six size classes, in inches (0.02, 0.025, 0.035, 0.045, 0.055 and 0.125).
const BASES: [f64; 6] = [0.02, 0.025, 0.035, 0.045, 0.055, 0.125];

/// Two distances within this are a tie, which goes to the smaller class: `0.04` is not exactly half way between `0.035` and `0.045` in a float.
const TIE: f64 = 1.0e-9;

/// A mark, by the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Mark {
    /// `none`, a name draw.io does not register, and no value: no mark.
    None,
    /// `classic`, `classicThin`.
    Classic,
    /// `block`, `blockThin`.
    Block,
    /// `open`, `openThin`.
    Open,
    /// `oval`, `circle`.
    Oval,
    /// `box`.
    Box,
    /// `diamond`, `diamondThin`.
    Diamond,
    /// `doubleBlock`.
    DoubleBlock,
    /// `ERone`.
    ErOne,
    /// `ERmandOne`.
    ErMandOne,
    /// `ERmany`.
    ErMany,
    /// `ERoneToMany`.
    ErOneToMany,
    /// `ERzeroToOne`.
    ErZeroToOne,
    /// `ERzeroToMany`.
    ErZeroToMany,
    /// `dash`, `baseDash`.
    Dash,
    /// `cross`, `circlePlus`, `halfCircle`, `async`, `openAsync`, `manyOptional`: the model's open arrow stands for them.
    Other,
}

impl Mark {
    /// The mark a name is (S-R29's names; case counts). `None` for no name.
    pub(in crate::model) fn of(name: Option<&str>) -> Mark {
        match name {
            Some("classic" | "classicThin") => Mark::Classic,
            Some("block" | "blockThin") => Mark::Block,
            Some("open" | "openThin") => Mark::Open,
            Some("oval" | "circle") => Mark::Oval,
            Some("box") => Mark::Box,
            Some("diamond" | "diamondThin") => Mark::Diamond,
            Some("doubleBlock") => Mark::DoubleBlock,
            Some("ERone") => Mark::ErOne,
            Some("ERmandOne") => Mark::ErMandOne,
            Some("ERmany") => Mark::ErMany,
            Some("ERoneToMany") => Mark::ErOneToMany,
            Some("ERzeroToOne") => Mark::ErZeroToOne,
            Some("ERzeroToMany") => Mark::ErZeroToMany,
            Some("dash" | "baseDash") => Mark::Dash,
            Some("cross" | "circlePlus" | "halfCircle" | "async" | "openAsync" | "manyOptional") => Mark::Other,
            _ => Mark::None,
        }
    }

    /// The model's line end for the mark, filled or hollow (`BeginArrow` and `EndArrow`): the table, 0 for none.
    pub(in crate::model) fn code(self, filled: bool) -> u8 {
        match self {
            Mark::None => 0,
            Mark::Classic => {
                if filled {
                    5
                } else {
                    17
                }
            }
            Mark::Block => {
                if filled {
                    4
                } else {
                    16
                }
            }
            Mark::Open | Mark::Other => 1,
            Mark::Oval => {
                if filled {
                    10
                } else {
                    20
                }
            }
            Mark::Box => {
                if filled {
                    11
                } else {
                    21
                }
            }
            Mark::Diamond => 22,
            Mark::DoubleBlock => {
                if filled {
                    39
                } else {
                    40
                }
            }
            Mark::ErOne | Mark::Dash => 24,
            Mark::ErMandOne => 25,
            Mark::ErMany => 27,
            Mark::ErOneToMany => 28,
            Mark::ErZeroToOne => 30,
            Mark::ErZeroToMany => 29,
        }
    }

    /// Whether the model draws something near the mark and not the mark: a filled diamond (the model's is hollow only), and the marks that are given the nearest (a dash, a cross and the rest).
    pub(in crate::model) fn approximate(self, filled: bool) -> bool {
        match self {
            Mark::Diamond => filled,
            Mark::Dash | Mark::Other => true,
            _ => false,
        }
    }
}

/// The size class, 0 to 5, of a mark of `size` px on a line of `width` px: the class whose base is nearest `0.005 * (size + width) - 0.01 * width` inches, ties to the smaller
/// class. A number that is not finite reads as its default (6 px, and a line of 1 px).
pub(in crate::model) fn arrow_size(size: f64, width: f64) -> u8 {
    let size = if size.is_finite() { size } else { 6.0 };
    let width = if width.is_finite() { width } else { 1.0 };
    nearest_end_size(0.005 * (size + width) - 0.01 * width)
}

/// The size class, 0 to 5, whose base is nearest `wanted` inches, ties to the smaller class. A number that is not finite is the class 0.
pub fn nearest_end_size(wanted: f64) -> u8 {
    let mut best = 0usize;
    let mut gap = f64::INFINITY;
    for (class, base) in BASES.iter().enumerate() {
        let d = (base - wanted).abs();
        if d + TIE < gap {
            best = class;
            gap = d;
        }
    }
    u8::try_from(best).unwrap_or(0)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/connectors/arrows/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/mxfile/src/model/connectors/arrows/kani_proofs.rs"]
mod kani_proofs;
