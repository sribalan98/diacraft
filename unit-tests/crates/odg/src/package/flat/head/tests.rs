use super::super::*;
use crate::package::flat::tests::*;

#[test]
fn the_prefix_an_attribute_is_written_under_is_the_least_one_bound_to_the_office_namespace() {
    let h = |root: String| head(format!("{root}</x>").as_bytes()).expect("a root");
    // The default namespace only: no prefix to write an attribute under.
    assert_eq!(h(format!("<document xmlns=\"{O}\">")).attr_prefix, None);
    // Prefixes bound to other namespaces are not the office one; of those bound to it the least is taken, the default namespace never.
    let many = h(format!("<document xmlns=\"{O}\" xmlns:a=\"urn:a\" xmlns:z=\"{O}\" xmlns:m=\"{O}\" xmlns:b=\"urn:b\">"));
    assert_eq!(many.attr_prefix.as_deref(), Some("m"));
    assert_eq!(many.declarations.len(), 5);
    // A prefix rebound later in the tag is what it was last bound to.
    assert_eq!(h(format!("<o:document xmlns:o=\"urn:other\" xmlns:o=\"{O}\">")).prefix(), "o");
}
