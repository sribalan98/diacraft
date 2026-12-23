use super::*;

#[test]
fn the_editing_groups_controls_name_their_section() {
    assert_eq!(Add::from_args(r#"{"section":"Prop"}"#), Some(Add::Data));
    assert_eq!(Add::from_args(r#"{"section":"hyperlink"}"#), Some(Add::Link));
    assert_eq!(Add::from_args(r#"{"section":"Actions"}"#), Some(Add::Action));
    assert_eq!(Add::from_word("Shape Data"), Some(Add::Data));
    assert_eq!(Add::from_args(r#"{"section":"Geometry1"}"#), None);
    assert_eq!(Add::from_args("{}"), None);
    assert_eq!(Add::from_args("not json"), None);
}
