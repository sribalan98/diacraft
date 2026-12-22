//! Kani proofs that turns and flips of a vector undo each other bit for bit ([`Way::turned`]), for every two `f64`, NaN and the infinities included:
//! four right turns, a left and a right turn in either order, and each flip applied twice.

use super::super::P;
use super::super::kani_proofs::any_vector;
use super::Way;

/// Whether two vectors are the same bit for bit (`-0.0` is not `0.0`, and a NaN is the same as itself).
fn same(a: P, b: P) -> bool {
    a.0.to_bits() == b.0.to_bits() && a.1.to_bits() == b.1.to_bits()
}

/// Four quarter turns right put every vector back as it was, bit for bit: a turn only swaps the coordinates and changes a sign.
#[kani::proof]
fn four_right_turns_are_no_turn() {
    let v = any_vector();
    let once = Way::Right.turned(v);
    let back = Way::Right.turned(Way::Right.turned(Way::Right.turned(once)));
    assert!(same(back, v));
    kani::cover!(!same(once, v), "one quarter turn moves a vector");
    kani::cover!(v.0.is_nan() & v.1.is_infinite(), "a vector of no number and an infinity comes back too");
}

/// A quarter turn left undoes a quarter turn right, and a right one a left one, bit for bit.
#[kani::proof]
fn a_left_turn_undoes_a_right_turn_and_a_right_turn_a_left() {
    let v = any_vector();
    assert!(same(Way::Left.turned(Way::Right.turned(v)), v));
    assert!(same(Way::Right.turned(Way::Left.turned(v)), v));
    kani::cover!(!same(Way::Left.turned(v), Way::Right.turned(v)), "a left turn and a right turn go apart");
}

/// Each flip applied twice is no flip, bit for bit.
#[kani::proof]
fn each_flip_applied_twice_is_no_flip() {
    let v = any_vector();
    let way = if kani::any() { Way::FlipHorizontal } else { Way::FlipVertical };
    assert!(way.is_flip());
    assert!(same(way.turned(way.turned(v)), v));
    kani::cover!(!same(way.turned(v), v) & (way == Way::FlipHorizontal), "a horizontal flip moves a vector");
    kani::cover!(!same(way.turned(v), v) & (way == Way::FlipVertical), "a vertical flip moves a vector");
}
