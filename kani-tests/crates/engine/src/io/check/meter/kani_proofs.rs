//! Kani harness of the steps a save check takes: charged before the work, and spent for good once past the budget.

/// The checker's `Meter` (the steps a comparison takes, charged before the work) for **three** charges in a row of any steps within any budget: the steps never go down
/// and are held at the largest number; a charge is within the budget exactly when the steps so far are; and the meter is spent exactly when they are past it, and stays so.
#[kani::proof]
fn a_comparisons_steps_are_charged_before_the_work_and_once_past_the_budget_it_stays_past() {
    use super::Meter;
    let max: u64 = kani::any();
    let meter = Meter::new(max);
    let mut steps = 0u128;
    let mut spent = false;
    for _ in 0..3 {
        let n: usize = kani::any();
        let within = meter.charge(n);
        steps += n as u128;
        let held = steps.min(u128::from(u64::MAX));
        assert!(within == (held <= u128::from(max)));
        assert!(meter.exhausted() == !within && meter.check().is_err() == !within);
        assert!(!(spent & within));
        spent |= !within;
    }
    kani::cover!(spent, "a comparison past its budget");
}
