//! Kani proof of the ids of a shape's standard glue points ([`Placed::id`] and [`Placed::row`]), for **every** row, id and set of flips: each undoes
//! the other, so a connector's end comes back on the row it was glued to.

use super::super::*;

/// [`Placed::id`] and [`Placed::row`], for **every** row, every id and each of the eight flag sets: each undoes the other, so an end comes back on the row it was glued to; a standard row has a
/// standard id, and any other row is its own id.
#[kani::proof]
fn a_row_named_by_its_place_is_read_back_as_the_same_row() {
    let placed = Placed { beside: kani::any(), across: (kani::any(), kani::any()) };
    let (row, id): (u32, u32) = (kani::any(), kani::any());
    let named = placed.id(row);
    assert!(placed.row(named) == row);
    assert!(placed.id(placed.row(id)) == id);
    assert!((named < 4) == (row < 4));
    if row >= 4 {
        assert!(named == row);
    }
    kani::cover!(!placed.beside & placed.across.0 & (row == 1) & (named == 1), "the left side mirrored across is the right side's point");
    kani::cover!(placed.beside & placed.across.1 & (row == 0) & (named == 2), "the top mirrored down is the bottom's point");
    kani::cover!(row == u32::MAX, "the last row");
}
