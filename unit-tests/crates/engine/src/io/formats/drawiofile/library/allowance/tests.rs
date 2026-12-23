use super::*;

pub(super) fn cost() -> InstanceCost {
    InstanceCost { first_model: 100, each_model: 10, first_memo: 1000, each_memo: 500, each_steps: 5 }
}

#[test]
fn a_take_that_does_not_fit_takes_nothing() {
    let mut room = Allowance { limit: 4_000, model: 0, memo: vec![0, 0] };
    let on = BTreeMap::from([(0_usize, 4_u64)]);
    // 100 of the master, 130 of the instances and 2500 of memo.
    assert!(room.take(100, Some(&cost()), &on));
    assert_eq!((room.model, room.memo.clone()), (230, vec![2500, 0]));
    let other = BTreeMap::from([(1_usize, 2_u64)]);
    // The other page asks less than the first, so only the model counts for it: 230 + 210 + 2500 fit.
    assert!(room.take(100, Some(&cost()), &other));
    assert!(!room.take(1_100, None, &BTreeMap::new()));
    assert_eq!((room.model, room.memo.clone()), (440, vec![2500, 1500]));
}
