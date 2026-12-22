//! Kani harnesses of the fields of a call: their count against one budget.

impl super::Tally {
    /// The fields counted as skipped, and whether the budget is spent.
    fn skipped_and_over(&self) -> (usize, bool) {
        (self.skipped, self.over)
    }
}

/// `draw::fields::Tally::charge` (the fields of a call counted against one budget before any is worked out, MAX_FIELDS_PER_CALL) for **three** shapes in a row, each of any
/// count of fields, against any budget short of the largest number: a shape is kept exactly when it has fields, holds no more than `MAX_FIELDS`, the fields counted so far and its own (those of the shapes
/// skipped too) are within the budget, and no shape before passed it; **the fields of the shapes kept never pass the budget**; once a shape passes it no shape is kept after; the
/// fields of the shapes of more than `MAX_FIELDS` are counted as skipped, and never wrap.
#[kani::proof]
fn the_fields_of_a_call_are_counted_against_one_budget_and_none_kept_past_it() {
    use super::{MAX_FIELDS, Tally};
    let limit: usize = kani::any();
    // The calls' budgets are 100,000 and 10,000 fields; the largest number would be none.
    kani::assume(limit < usize::MAX);
    let mut tally = Tally::new(limit);
    let (mut counted, mut kept, mut skipped) = (0u128, 0u128, 0u128);
    let mut passed = false;
    let (mut skipped_one, mut kept_after_skip, mut stopped) = (false, false, false);
    for _ in 0..3 {
        let count: usize = kani::any();
        let took = tally.charge(count);
        let before = passed;
        if !passed && count > 0 {
            counted += count as u128;
            passed = counted > limit as u128;
        }
        let want = !passed && count > 0 && count <= MAX_FIELDS;
        assert!(took == want);
        if took {
            kept += count as u128;
            kept_after_skip |= skipped_one;
        } else if !passed && count > MAX_FIELDS {
            skipped += count as u128;
            skipped_one = true;
        }
        stopped |= before & (count > 0) & (count <= MAX_FIELDS);
        let (seen_skipped, over) = tally.skipped_and_over();
        assert!(over == passed);
        assert!(seen_skipped as u128 == skipped.min(usize::MAX as u128));
        assert!(kept <= limit as u128);
    }
    kani::cover!(kept_after_skip, "a shape kept after a shape of too many fields was skipped");
    kani::cover!(stopped, "a shape refused after the budget was passed");
}
