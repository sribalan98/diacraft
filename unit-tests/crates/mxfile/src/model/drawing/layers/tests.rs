use super::*;

#[test]
fn a_layers_name_is_its_value_trimmed_or_its_place() {
    assert_eq!(layer_name(Some("  Notes "), 3), "Notes");
    assert_eq!(layer_name(Some(""), 4), "Layer 4");
    assert_eq!(layer_name(None, 1), "Layer 1");
    assert_eq!(layer_name(Some(" \t "), 2), "Layer 2");
    assert_eq!(layer_name(Some("a\u{1b}b"), 1), "a b");
    assert_eq!(layer_name(Some(&"x".repeat(300)), 1).chars().count(), 255);
}

#[test]
fn a_part_of_a_layer_is_named_by_its_id_and_a_number_of_two_or_more() {
    assert_eq!([whole_id("L2_2"), whole_id("1_10"), whole_id("a_b_3")], [Some("L2"), Some("1"), Some("a_b")]);
    assert_eq!([whole_id("L2"), whole_id("L2_1"), whole_id("L2_02"), whole_id("L2_"), whole_id("L2_2a")], [None; 5]);
}
