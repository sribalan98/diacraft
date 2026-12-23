//! Kani proof that the first seed of a sketch is a whole number from 1 to 65,535 for every key ([`seed_from`]).

use super::*;

/// `seed_from` (`1 + (splitmix64(key) mod 65535)`) for **every** key: a whole number from 1 to 65,535, never 0, so a seed written is never the 0 that asks for
/// a first seed again. (Covers name keys: one that asks for a given seed asks the solver to undo the mix.)
#[kani::proof]
fn a_first_sketch_seed_is_a_whole_number_from_1_to_65535() {
    let key: u64 = kani::any();
    let seed = seed_from(key);
    assert!((1.0..=65_535.0).contains(&seed));
    assert!(seed == seed.trunc());
    kani::cover!(key == u64::MAX, "the largest key");
    kani::cover!(key == 0, "the key 0");
}
