//! Kani proofs of a piece of a cubic held in the box of its ends (`held_in_its_box`), at its last halving for every cubic, and
//! at the one before it for every cubic level with the x axis.
//!
//! **Not proved here:** `roots` (two pushes at most, by reading), `split` (its two halves share `middle`, by reading) and `cubic_pieces` as a whole (a square root, a sort
//! of the cuts and the halving's recursion to the twelfth halving).
use super::super::super::shapes::poly::*;

/// A point of a cubic: two finite numbers.
fn any_point() -> (f64, f64) {
    let p: (f64, f64) = (kani::any(), kani::any());
    kani::assume(p.0.is_finite() & p.1.is_finite());
    p
}

/// Whether `p` is in the box of the ends `a` and `b`.
fn inside(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0.min(b.0) <= p.0) & (p.0 <= a.0.max(b.0)) & (a.1.min(b.1) <= p.1) & (p.1 <= a.1.max(b.1))
}

/// `held_in_its_box` at its last halving (`MOST_HALVINGS`, where it halves no more) for **every** cubic of four finite points: one curve is written, it ends at the cubic's
/// end, both its control points lie in the box of the cubic's two ends, and a control point that was in that box is written as it was.
#[kani::proof]
fn at_its_last_halving_a_cubics_control_points_are_written_inside_the_box_of_its_ends() {
    let piece: Cubic = [any_point(), any_point(), any_point(), any_point()];
    let [a, c1, c2, b] = piece;
    let mut out = Vec::new();
    assert!(held_in_its_box(piece, MOST_HALVINGS, &mut out).is_some());
    assert!(out.len() == 1);
    let Some(&Seg::Curve(w1, w2, end)) = out.first() else {
        panic!("a curve is written");
    };
    assert!(end == b);
    assert!(inside(w1, a, b) & inside(w2, a, b));
    if inside(c1, a, b) {
        assert!(w1 == c1);
    }
    if inside(c2, a, b) {
        assert!(w2 == c2);
    }
    kani::cover!(!inside(c1, a, b) & !inside(c2, a, b), "both control points past the box");
    kani::cover!(inside(c1, a, b) & (a != b), "a control point in the box");
}

/// A cubic level with the x axis: four points whose x is each at most 10^300 across (the halves of a cubic of points further apart than the largest number are not
/// numbers), and whose y is 0.
fn level_cubic() -> Cubic {
    let mut piece = [(0.0, 0.0); 4];
    for point in &mut piece {
        let x: f64 = kani::any();
        kani::assume(x.abs() <= 1.0e300);
        *point = (x, 0.0);
    }
    piece
}

/// `held_in_its_box` one halving before its last for the cubic `piece`: one or two curves are written, the last ends at the cubic's end, and the control points of each lie
/// in the box of its own ends (the first starts at the cubic's start, the second where the first ends). → how many were written.
fn held_one_halving_before_the_last(piece: Cubic) -> usize {
    let [a, _, _, b] = piece;
    let mut out = Vec::new();
    assert!(held_in_its_box(piece, MOST_HALVINGS - 1, &mut out).is_some());
    assert!((out.len() == 1) | (out.len() == 2));
    let mut start = a;
    for seg in &out {
        let Seg::Curve(w1, w2, end) = *seg else {
            panic!("a curve is written");
        };
        assert!(inside(w1, start, end) & inside(w2, start, end));
        start = end;
    }
    assert!(start == b);
    out.len()
}

/// `held_one_halving_before_the_last` for **every** cubic level with the x axis. (The eight numbers of a cubic in any direction took 280 s, near the 300 s that
/// `cargo xtask kani` gives a harness, and the same harness for a cubic level with the y axis 270 s, so only this one is kept: the halving is decided on both axes at
/// once, and each is held in its box whatever it decides, as the last-halving harness proves for every cubic.)
#[kani::proof]
#[kani::unwind(5)]
fn one_halving_before_the_last_a_cubic_level_with_the_x_axis_is_held_in_the_box_of_each_pieces_ends() {
    let written = held_one_halving_before_the_last(level_cubic());
    kani::cover!(written == 2, "a piece halved");
    kani::cover!(written == 1, "a piece held as it is");
}
