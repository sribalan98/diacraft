use super::*;

#[test]
fn a_parse_is_held_to_the_items_a_tree_may_have_and_to_the_containers_depth_and_attributes() {
    let mut container = diacraft_container::Limits::default();
    container.xml.max_nodes = 5_000;
    container.xml.max_depth = 77;
    container.xml.max_attr_bytes = 4_321;
    // The pool's items when they are fewer than the container's, and the container's when they are not; depth and attribute size are the container's.
    let fewer = xml_limits(&container, 1_000);
    assert_eq!((fewer.max_nodes, fewer.max_depth, fewer.max_attr_bytes), (1_000, 77, 4_321));
    let more = xml_limits(&container, 1_000_000);
    assert_eq!(more.max_nodes, 5_000);
    assert_eq!(xml_limits(&container, u64::MAX).max_nodes, 5_000);
}

#[test]
fn a_flag_is_one_or_true_zero_or_false_and_nothing_else() {
    for (text, want) in [("1", Some(true)), ("true", Some(true)), ("0", Some(false)), ("false", Some(false))] {
        assert_eq!(setting(text), want, "{text}");
    }
    for text in ["", "2", "yes", "True", "FALSE", " 1", "1 ", "01", "-1"] {
        assert_eq!(setting(text), None, "{text:?}");
    }
}
