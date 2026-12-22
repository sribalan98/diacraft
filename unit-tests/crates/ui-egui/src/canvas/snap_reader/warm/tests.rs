use super::*;

#[test]
fn warm_sorts_and_dedups_the_shapes_that_move_so_that_two_orders_are_one() {
    assert_eq!(Warm::new(&[5, 2, 5, 9, 2], Kind::Turn), Warm::new(&[9, 5, 2], Kind::Turn));
    assert_eq!(Warm::new(&[5, 2], Kind::Turn).moving, [2, 5]);
    assert_ne!(Warm::new(&[1], Kind::Turn), Warm::new(&[1], Kind::Box { framed: false }));
    assert_ne!(Warm::new(&[1], Kind::Box { framed: true }), Warm::new(&[1], Kind::Box { framed: false }));
}
