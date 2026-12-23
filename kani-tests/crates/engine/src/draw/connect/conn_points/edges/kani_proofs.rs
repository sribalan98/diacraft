//! Kani proofs of the cells charged for each geometry row type, one unknown type and no type ([`cells_read`]), and that two blanks, `GUARD` in any
//! mix of cases and an ASCII character start a guarded formula exactly when that character is `(` ([`is_guard`]).

use super::*;

#[kani::proof]
#[kani::unwind(22)]
fn connection_point_walk_charges_the_cells_of_each_row_type() {
    let rows = [
        (None, 0),
        (Some("Unknown"), 0),
        (Some("MoveTo"), 2),
        (Some("RelMoveTo"), 2),
        (Some("LineTo"), 2),
        (Some("RelLineTo"), 2),
        (Some("ArcTo"), 3),
        (Some("SplineKnot"), 3),
        (Some("PolylineTo"), 3),
        (Some("RelQuadBezTo"), 4),
        (Some("InfiniteLine"), 4),
        (Some("EllipticalArcTo"), 6),
        (Some("RelEllipticalArcTo"), 6),
        (Some("SplineStart"), 6),
        (Some("RelCubBezTo"), 6),
        (Some("Ellipse"), 6),
        (Some("NURBSTo"), 7),
    ];
    let i: usize = kani::any();
    kani::assume(i < rows.len());
    let (row, expected) = rows[i];
    let n = cells_read(row);
    assert_eq!(n, expected);
    kani::cover!(n == 0, "no known cells");
    kani::cover!(n == 7, "largest row");
}

#[kani::proof]
#[kani::unwind(12)]
fn connection_point_guard_recognizes_case_and_open_paren() {
    let mut bytes = *b"  GUARD(";
    let lower: [bool; 5] = kani::any();
    for (letter, fold) in bytes[2..7].iter_mut().zip(lower) {
        if fold {
            letter.make_ascii_lowercase();
        }
    }
    let last: u8 = kani::any();
    kani::assume(last.is_ascii());
    bytes[7] = last;
    let protected = is_guard(std::str::from_utf8(&bytes).unwrap());
    assert_eq!(protected, last == b'(');
    kani::cover!(protected & (lower == [true; 5]), "lowercase guard after leading blanks");
    kani::cover!(!protected & (last == b'S'), "a longer word is unprotected");
}
