use super::*;

#[test]
fn points_are_charged_to_their_cap() {
    let mut out = Out::new(1_000);
    assert!(out.charge_points(MAX_POINTS));
    assert!(!out.charge_points(1));
    assert_eq!(out.refused, Some(Refusal::Points));
}
