use super::*;

#[test]
fn a_name_is_made_of_a_label() {
    assert_eq!(name_of("Cost"), "Cost");
    assert_eq!(name_of("  Cost / unit (EUR) "), "Cost_unit_EUR");
    assert_eq!(name_of("7 days"), "_7_days");
    assert_eq!(name_of("???"), "");
    assert_eq!(name_of("a__b"), "a__b");
    assert_eq!(name_of(&"x".repeat(500)).chars().count(), MAX_NAME_CHARS);
    let taken: HashSet<String> = ["cost".to_owned(), "cost_2".to_owned()].into();
    assert_eq!(free_name("Cost", &taken), "Cost_3", "ignoring case");
    assert_eq!(free_name("Other", &taken), "Other");
}
