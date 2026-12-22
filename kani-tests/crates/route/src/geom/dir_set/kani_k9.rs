//! Kani proof of the ways an end may leave by ([`DirSet`]), for **every** way and every byte a set could hold: a set of one way holds that way alone
//! and gives it as its single way, and the set of every way has no single one.

use super::super::kani_k9::any_dir;
use super::DirSet;

/// A set of one way holds that way and no other, is not "any" and its single way is that way; the set of every way holds all four and has no single way.
/// Of all 256 bytes a set could hold, exactly the four of one way below bit 4 have a single way, and it is the way the set holds.
#[kani::proof]
fn a_set_of_one_way_is_that_way_alone() {
    let (d, e) = (any_dir(), any_dir());
    let one = DirSet::only(d);
    assert!(one.contains(e) == (e == d));
    assert!(!one.is_any());
    assert!(one.single() == Some(d));
    assert!(DirSet::ANY.contains(e) & DirSet::ANY.is_any() & DirSet::ANY.single().is_none());
    let bits: u8 = kani::any();
    let set = DirSet(bits);
    match set.single() {
        Some(way) => {
            assert!((bits == 1 << way.index()) & set.contains(way));
        }
        None => {
            assert!((bits != 1) & (bits != 2) & (bits != 4) & (bits != 8));
        }
    }
}
