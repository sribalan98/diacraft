//! Kani harnesses for the number a reference gives a row ([`row_number_to_ix`], [`ix_to_row_number`]) and the number a new row is named by ([`next_row_number`]): a number two
//! rows share would lose one of them.

use super::{ix_to_row_number, next_row_number, row_number_to_ix};

/// [`row_number_to_ix`] and [`ix_to_row_number`], in Geometry and outside it, for **every** number and **every** `IX`: each gives back what the other was given wherever it gives an
/// answer; a Geometry row's number is its `IX`, and any other row's is its `IX` and one; and the only ones with no answer are row 0 and the largest `IX`, both outside Geometry.
#[kani::proof]
fn a_row_number_and_an_ix_give_each_other_back_wherever_both_exist() {
    let geometry: bool = kani::any();
    let given: u32 = kani::any();
    let more = u64::from(!geometry);
    let ix = row_number_to_ix(geometry, given);
    assert!(ix.is_none() == (!geometry && given == 0));
    if let Some(ix) = ix {
        assert!(u64::from(ix) + more == u64::from(given));
        assert!(ix_to_row_number(geometry, ix) == Some(given));
    }
    let number = ix_to_row_number(geometry, given);
    assert!(number.is_none() == (!geometry && given == u32::MAX));
    if let Some(number) = number {
        assert!(u64::from(given) + more == u64::from(number));
        assert!(row_number_to_ix(geometry, number) == Some(given));
    }
    kani::cover!(ix.is_none(), "row 0 outside Geometry");
    kani::cover!(number.is_none(), "the largest IX outside Geometry");
    kani::cover!(geometry & (given == 0), "row 0 of a Geometry section");
}

/// The standard library's sort of a list past its twenty elements, where [`next_row_number`]'s harnesses never come: their lists are of three at most, and shorter ones are sorted by
/// insertion. Without it the solver, which is not told the length of the list the zeros were taken out of, would walk that sort too.
#[expect(dead_code, reason = "the stub's stand-in for `ipnsort`: only `kani::stub` names it")]
fn no_long_sort<T, F: FnMut(&T, &T) -> bool>(_: &mut [T], _: &mut F) {
    assert!(false, "a list of three numbers at most is sorted by insertion");
}

/// [`next_row_number`] of **every** `N` numbers, in any order, with any repeats and any zeros among them: a number from 1 that none of them is, with every number from 1 below it
/// among them, so it is the least. Gives the numbers and the answer.
fn next_row_law<const N: usize>() -> ([u32; N], u32) {
    let taken: [u32; N] = kani::any();
    let next = next_row_number(&taken);
    assert!(next.is_some());
    let next = next.unwrap_or(0);
    assert!(next >= 1 && !taken.contains(&next));
    // `N` numbers fill at most the places 1 to `N`, so the least free one is at most one more.
    let mut below = 1;
    for _ in 0..N {
        assert!(below >= next || taken.contains(&below));
        below += 1;
    }
    assert!(next <= below);
    (taken, next)
}

/// The first row made is row 1.
#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(core::slice::sort::unstable::ipnsort, no_long_sort)]
fn the_first_row_is_named_by_one() {
    let (_, next) = next_row_law::<0>();
    assert!(next == 1);
}

#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(core::slice::sort::unstable::ipnsort, no_long_sort)]
fn the_next_row_beside_one_is_named_by_the_least_number_not_taken() {
    let (taken, next) = next_row_law::<1>();
    kani::cover!(next == 2, "row 1 is taken");
    kani::cover!((next == 1) & (taken[0] == 0), "a zero is no row number");
}

#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(core::slice::sort::unstable::ipnsort, no_long_sort)]
fn the_next_row_beside_two_is_named_by_the_least_number_not_taken() {
    let (taken, next) = next_row_law::<2>();
    kani::cover!((next == 3) & (taken[0] == 2), "both are taken, the later first");
    kani::cover!((next == 2) & (taken[0] == taken[1]), "one number twice");
    kani::cover!((next == 1) & (taken[0] == u32::MAX), "the largest number is taken and 1 is free");
}

#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(core::slice::sort::unstable::ipnsort, no_long_sort)]
fn the_next_row_beside_three_is_named_by_the_least_number_not_taken() {
    let (taken, next) = next_row_law::<3>();
    kani::cover!((next == 4) & (taken[0] == 3) & (taken[1] == 1), "all three are taken, out of order");
    kani::cover!((next == 2) & (taken[0] == 3) & (taken[2] == 1), "a gap between two");
    kani::cover!((next == 3) & (taken[0] == taken[2]), "a repeat among them");
    kani::cover!((next == 2) & (taken[1] == 0) & (taken[2] == 0), "two zeros among them");
}
