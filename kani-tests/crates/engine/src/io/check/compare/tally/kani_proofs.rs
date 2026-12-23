//! Kani harness of the save checker's classes and its tally: each class has a bit of its own, and an add counts only its class.

/// `check::Class::bit` and the checker's `Tally` (the classes of what a save would lose, and what it counts of each) for **every** class of `ALL` (at most the 32 bits
/// of a set), two adds of any counts and a set of flags: each class has a bit of its own, below 2 to the number of classes; an add counts only its class, held at the
/// largest number; and the flags add one to each class they hold. The bound is stated by `ALL`, not by a count of classes, so it stays true when a class is added.
#[kani::proof]
#[kani::unwind(27)]
fn a_class_of_a_loss_has_a_bit_of_its_own_and_is_counted_alone() {
    use super::{ALL, Tally};
    assert!(ALL.len() <= 32);
    let (i, j): (usize, usize) = (kani::any(), kani::any());
    kani::assume(i < ALL.len() && j < ALL.len());
    let (ci, cj) = (ALL[i], ALL[j]);
    assert!(u64::from(ci.bit()) < 1u64 << ALL.len() && ci.bit().count_ones() == 1);
    assert!((ci.bit() == cj.bit()) == (i == j));
    let (a, b): (u64, u64) = (kani::any(), kani::any());
    let mut tally = Tally::default();
    tally.add(ci, a);
    tally.add(cj, b);
    let both = if i == j { a.saturating_add(b) } else { a };
    assert!(tally.count(ci) == both);
    let k: usize = kani::any();
    kani::assume(k < ALL.len() && k != i && k != j);
    assert!(tally.count(ALL[k]) == 0);
    let flags: u32 = kani::any();
    let before = tally.count(ALL[k]);
    tally.flagged(flags);
    assert!(tally.count(ALL[k]) == before + u64::from(flags & ALL[k].bit() != 0));
    kani::cover!((i != j) & (tally.count(cj) == b.saturating_add(1)), "a class added to and flagged");
}
