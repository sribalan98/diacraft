//! Kani proofs of the four ways ([`Dir`]), for **every** way and index: a way and its index give each other back, the opposite way is two quarters
//! round and its own inverse, and a turn costs 0 straight on, 1 for a quarter and is never a reversal ([`turn_cost`]).

use super::super::kani_k9::any_dir;
use super::super::turn_cost;
use super::{DIRS, Dir};

/// Every way is its index and back, and every index is a way by its last two bits.
#[kani::proof]
fn a_ways_index_and_the_way_of_an_index_are_inverse() {
    let d = any_dir();
    assert!(d.index() < 4);
    assert!(Dir::from_index(d.index()) == d);
    assert!(DIRS[d.index()] == d);
    let i: usize = kani::any();
    assert!(Dir::from_index(i).index() == i % 4);
}

/// The opposite way is another way, two quarters round, along the same axis and the other way along it, and the opposite of the opposite is the way.
#[kani::proof]
fn the_opposite_way_is_two_quarters_round_and_its_own_inverse() {
    let d = any_dir();
    let o = d.opposite();
    assert!(o != d);
    assert!(o.opposite() == d);
    assert!(o.index() == (d.index() + 2) % 4);
    assert!(o.is_level() == d.is_level());
    let ((x, y), (ox, oy)) = (d.vector(), o.vector());
    assert!((ox == -x) & (oy == -y));
}

/// A turn from any way to any way: 0 bends straight on, none (refused) back the way it came, and 1 for a quarter turn, which is exactly a change of axis;
/// the same both ways round.
#[kani::proof]
fn a_turn_costs_nothing_straight_on_one_for_a_quarter_and_is_never_a_reversal() {
    let (from, to) = (any_dir(), any_dir());
    let cost = turn_cost(from, to);
    let want = if to == from {
        Some(0)
    } else if to == from.opposite() {
        None
    } else {
        Some(1)
    };
    assert!(cost == want);
    assert!((cost == Some(1)) == (from.is_level() != to.is_level()));
    assert!(turn_cost(to, from) == cost);
}
