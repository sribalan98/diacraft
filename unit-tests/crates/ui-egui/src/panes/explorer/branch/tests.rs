use super::*;

#[test]
fn a_master_is_listed_under_what_its_pattern_flags_say() {
    assert_eq!(Branch::of_master(None), Branch::Masters);
    assert_eq!(Branch::of_master(Some(0)), Branch::Masters);
    assert_eq!(Branch::of_master(Some(1)), Branch::LinePatterns);
    assert_eq!(Branch::of_master(Some(65)), Branch::LinePatterns);
    assert_eq!(Branch::of_master(Some(2)), Branch::LineEnds);
    assert_eq!(Branch::of_master(Some(1026)), Branch::LineEnds);
    assert_eq!(Branch::of_master(Some(4100)), Branch::FillPatterns);
    assert_eq!(Branch::of_master(Some(20484)), Branch::FillPatterns);
}
