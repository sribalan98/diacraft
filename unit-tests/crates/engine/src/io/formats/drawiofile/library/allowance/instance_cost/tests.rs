use super::*;

use super::super::tests::cost;

#[test]
fn the_instances_of_a_master_take_the_first_and_then_each_after_it() {
    let cost = cost();
    assert_eq!((cost.model_of(0), cost.model_of(1), cost.model_of(4)), (0, 100, 130));
    assert_eq!((cost.memo_of(0), cost.memo_of(1), cost.memo_of(4)), (0, 1000, 2500));
}

#[test]
fn the_memo_counts_no_more_instances_than_the_steps_are_enough_for() {
    let steps = Budget::DEFAULT_STEPS / 4;
    let cost = InstanceCost { each_steps: steps, ..cost() };
    assert_eq!(cost.memo_of(1_000_000), cost.memo_of(4));
}
