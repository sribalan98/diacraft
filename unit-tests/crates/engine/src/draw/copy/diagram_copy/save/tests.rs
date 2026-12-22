use super::*;

/// Instances that inherit their members repeat a member's `ID` once each: the next suffix is found at once, not by trying the taken ones.
#[test]
fn a_repeated_id_takes_the_next_suffix_without_trying_the_taken_ones() {
    crate::tally::draw::reset();
    let mut ids = CellIds::default();
    let made: Vec<String> = (0..2_000).map(|_| ids.take(5)).collect();
    let built = crate::tally::draw::ids_made();
    assert!(built <= 2_000, "{built} ids made for 2,000 shapes");
    assert_eq!(made.first().map(String::as_str), Some("s5"));
    assert_eq!(made.get(1).map(String::as_str), Some("s5_2"));
    assert_eq!(made.last().map(String::as_str), Some("s5_2000"));
    assert_eq!(ids.take(6), "s6");
}
