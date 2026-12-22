use super::*;

#[test]
fn a_cap_keeps_what_fits_and_refuses_what_does_not_and_stays_refused() {
    let mut cap = Cap::new(10);
    assert!(cap.charge(4) && cap.charge(6), "exactly the cap fits");
    assert_eq!(cap.left(), 0);
    assert!(cap.charge(0), "nothing more is no charge past it, until it has refused");
    assert!(!cap.charge(1), "one past it is refused");
    assert!(!cap.charge(0), "and once refused it stays refused, even for nothing");
    assert_eq!(cap.left(), 0);
    // What is refused is not kept: a charge that does not fit leaves the sum where it was.
    let mut cap = Cap::new(10);
    assert!(cap.charge(8));
    assert!(!cap.charge(3));
    assert_eq!((cap.used, cap.left()), (8, 0), "the sum kept never passes the cap, and a refused cap has no room");
}

#[test]
fn a_cap_never_wraps() {
    let mut cap = Cap::new(u64::MAX);
    assert!(cap.charge(u64::MAX));
    assert!(!cap.charge(1), "the sum would not fit in a u64");
    let mut cap = Cap::new(u64::MAX);
    assert!(cap.charge(u64::MAX - 1));
    assert!(!cap.charge(u64::MAX), "the sum overflows");
    assert_eq!(cap.used, u64::MAX - 1);
    let mut none = Cap::new(0);
    assert!(none.charge(0) && !none.charge(1));
}
