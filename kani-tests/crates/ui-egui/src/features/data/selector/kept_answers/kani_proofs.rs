//! Kani proof of how many of the kept answers go ([`too_many`]).

use super::too_many;

/// The most answers of the proof.
const MOST: usize = 4;

/// What the last `n` of `held` hold together, in a number that holds any such sum.
fn newest(held: &[usize], n: usize) -> u128 {
    held.iter().rev().take(n).map(|values| *values as u128).sum()
}

/// [`too_many`] for **every** list of up to four answers of any size and **every** limit below the largest number (there a sum that stops at the largest number is no more than the limit): the
/// newest never goes, the answers that stay are within the limit or are the newest alone, and no answer goes that would have fitted beside them.
#[kani::proof]
#[kani::unwind(6)]
fn the_oldest_answers_go_until_the_rest_fit_and_the_newest_never_goes() {
    let (sizes, count, most): ([usize; MOST], usize, usize) = (kani::any(), kani::any(), kani::any());
    kani::assume(count <= MOST && most < usize::MAX);
    let held = &sizes[..count];
    let go = too_many(held, most);
    assert!(go < count || (go == 0 && count == 0));
    let stay = count - go;
    assert!(stay <= 1 || newest(held, stay) <= most as u128);
    assert!(go == 0 || newest(held, stay + 1) > most as u128);
    kani::cover!((go == 2) & (stay == 2), "two of four go");
    kani::cover!((go == 3) & (sizes[3] > most), "the newest alone is over the limit, and stays");
    kani::cover!((go == 0) & (count == MOST), "all fit");
}
