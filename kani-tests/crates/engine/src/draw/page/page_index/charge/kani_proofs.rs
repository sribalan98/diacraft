//! Kani proof that an entry put in the page index is charged in place of the one it replaces (`Charge::inserted`): the entries' sum and the total
//! with the table are exact or stop at `u64::MAX`, for every new price and every old one within the sum. The table's own price is not proved.

use super::super::kani_proofs::charge;

#[kani::proof]
fn page_index_insert_credits_replaced_entries_and_saturates() {
    let (entries, old, new, table): (u64, u64, u64, u64) = kani::any();
    kani::assume(old <= entries);
    let mut state = charge(entries, table);
    let total = state.inserted(old, new, 1);
    let exact = u128::from(entries - old) + u128::from(new);
    let cap = u128::from(u64::MAX);
    assert_eq!(u128::from(state.entries), exact.min(cap));
    assert_eq!(u128::from(total), (exact + u128::from(state.table)).min(cap));
    kani::cover!((old == 0) & (new > 0) & (total < u64::MAX), "new entry");
    kani::cover!((old == new) & (old > 0) & (state.entries == entries), "equal-cost replacement");
    kani::cover!((old > new) & (state.entries < entries), "smaller replacement");
    kani::cover!((exact > cap) & (state.entries == u64::MAX), "entry counter saturates");
    kani::cover!((exact < cap) & (total == u64::MAX), "combined price saturates");
}
