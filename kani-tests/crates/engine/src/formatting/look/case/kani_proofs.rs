//! Kani harnesses of a run's case, read from its cells, beside a paragraph's direction.

/// `formatting::Case::from_cells` and `Direction::from_cell` for **every** `Case` and `Flags` cell and every `Style`: all capitals exactly for a
/// case that rounds to 1 (from 0.5 up to but not including 1.5), initial capitals for one that rounds to 2, and else small capitals exactly when the style has their bit; right to left
/// exactly for a `Flags` that rounds to 1. A number that is not one reads as 0. Each is read back from its own cells.
#[kani::proof]
fn a_runs_case_and_a_paragraphs_direction_are_their_cells_to_the_nearest_whole_number() {
    use super::{Case, SMALL_CAPS_BIT};
    use crate::formatting::Direction;
    let (case, style, flags): (f64, u32, f64) = (kani::any(), kani::any(), kani::any());
    let got = Case::from_cells(case, style);
    let want = if case >= 0.5 && case < 1.5 {
        Case::AllCaps
    } else if case >= 1.5 && case < 2.5 {
        Case::InitialCaps
    } else if style & SMALL_CAPS_BIT != 0 {
        Case::SmallCaps
    } else {
        Case::Normal
    };
    assert!(got == want);
    let rtl = Direction::from_cell(flags) == Direction::RightToLeft;
    assert!(rtl == (flags >= 0.5 && flags < 1.5));
    for c in [Case::Normal, Case::AllCaps, Case::InitialCaps, Case::SmallCaps] {
        let bits = if c == Case::SmallCaps { SMALL_CAPS_BIT } else { 0 };
        assert!(Case::from_cells(f64::from(c.cell()), bits) == c);
    }
    for d in [Direction::LeftToRight, Direction::RightToLeft] {
        assert!(Direction::from_cell(f64::from(d.cell())) == d);
    }
    kani::cover!((got == Case::SmallCaps) & case.is_nan(), "small capitals under a case that is no number");
    kani::cover!(rtl & (flags != 1.0), "a direction near 1");
}
