use std::sync::Arc;

use super::*;

fn el(name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawElement {
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children }
}

fn free(e: &RawElement) -> Vec<String> {
    free_prefixes(e).unwrap().prefixes.into_iter().collect()
}

/// A qualified name is an NCName or two joined by one colon: two colons, an empty side or a name that is no XML name is not one.
#[test]
fn a_qualified_name_has_at_most_one_colon_between_two_ncnames() {
    for good in ["a", "draw:rect", "xml:id", "xmlns", "xmlns:my", "a-b.c_d", "é:ü"] {
        assert!(is_qname(good), "{good}");
    }
    for bad in ["", ":a", "a:", "a:b:c", "1a", "a b", "my:a=\"1\" my:b", "a>b", "my:1x", "::"] {
        assert!(!is_qname(bad), "{bad}");
    }
}

/// A declaration binds the default namespace to anything but the two reserved ones, `xml` only to its own, no other prefix to it, and no prefix to the empty name or as `xmlns`.
#[test]
fn a_declaration_is_one_xml_namespaces_allows() {
    assert!(declaration_ok("", "") && declaration_ok("", "urn:a") && declaration_ok("my", "urn:a") && declaration_ok("xml", XML_URI));
    assert!(!declaration_ok("", XML_URI) && !declaration_ok("", XMLNS_URI));
    assert!(!declaration_ok("my", "") && !declaration_ok("my", XML_URI) && !declaration_ok("my", XMLNS_URI));
    assert!(!declaration_ok("xml", "urn:a") && !declaration_ok("xmlns", "urn:a") && !declaration_ok("a b", "urn:a"));
    assert_eq!((declared_by("xmlns"), declared_by("xmlns:my"), declared_by("my:x")), (Some(""), Some("my"), None));
}

/// The prefixes an element uses and does not declare where it uses them are the free ones: its own declarations bind its names and its descendants', a descendant's binds only
/// its own subtree, `xml` is always bound, and an element name with no prefix needs the default namespace (an attribute with none needs nothing).
#[test]
fn the_free_prefixes_are_the_ones_used_where_nothing_inside_declares_them() {
    let own = el("my:a", &[("xmlns:my", "urn:m"), ("my:k", "v"), ("xml:lang", "en"), ("plain", "1")], vec![]);
    assert_eq!(free(&own), Vec::<String>::new());
    // A descendant's declaration binds its subtree only: the sibling after it, and the attribute of the root, are free.
    let inner = el("my:b", &[("xmlns:my", "urn:m")], vec![RawNode::Element(el("my:c", &[], vec![]))]);
    let tree = el("x:a", &[("y:k", "v")], vec![RawNode::Element(inner), RawNode::Element(el("my:d", &[], vec![])), RawNode::Text(Arc::from("t"))]);
    assert_eq!(free(&tree), ["my", "x", "y"]);
    // An element name with no prefix needs the default namespace, unless the element or one above it in the markup declares it.
    assert_eq!(free(&el("a", &[], vec![])), [""]);
    assert_eq!(free(&el("a", &[("xmlns", "urn:d")], vec![RawNode::Element(el("b", &[], vec![]))])), Vec::<String>::new());
    // Each element, attribute and other node is a step.
    let counted = free_prefixes(&tree).unwrap();
    assert_eq!(counted.steps, (1 + 1) + (1 + 1) + 1 + 1 + 1, "{counted:?}");
}

/// Markup that holds a name that is no qualified name, or a declaration XML Namespaces does not allow, anywhere in it, has no free prefixes: it cannot be written.
#[test]
fn markup_with_a_name_or_a_declaration_namespaces_do_not_allow_is_refused_at_any_depth() {
    let deep = |bad: RawElement| el("a", &[], vec![RawNode::Element(el("b", &[], vec![RawNode::Element(bad)]))]);
    assert!(free_prefixes(&deep(el("c:d:e", &[], vec![]))).is_none());
    assert!(free_prefixes(&deep(el("c", &[("k:l:m", "v")], vec![]))).is_none());
    assert!(free_prefixes(&deep(el("c", &[("xmlns:p", "")], vec![]))).is_none());
    assert!(free_prefixes(&deep(el("xmlns:c", &[], vec![]))).is_none());
    assert!(free_prefixes(&deep(el("c", &[("xmlns:", "urn:x")], vec![]))).is_none());
}

/// A tree deeper than the writer lets kept markup be is walked with a stack of its own (the model drops a tree by recursion, so the test stays at a depth that drop takes).
#[test]
fn a_deep_tree_is_walked_with_a_stack_of_its_own() {
    let mut node = el("my:leaf", &[], vec![]);
    for _ in 0..2_000 {
        node = el("a", &[], vec![RawNode::Element(node)]);
    }
    assert_eq!(free(&node), ["", "my"]);
}

/// The bindings in force on an element of a tree are its own declarations over those of the elements above it; a path that leaves the tree stops where it left.
#[test]
fn the_bindings_in_force_are_each_element_s_over_its_parent_s() {
    let drawing = El { name: "o:drawing".to_owned(), attrs: vec![("xmlns:my".to_owned(), "urn:two".to_owned())], children: Vec::new() };
    let body = El { name: "o:body".to_owned(), attrs: vec![("xmlns:b".to_owned(), "urn:b".to_owned())], children: vec![Node::El(drawing)] };
    let root = El {
        name: "o:root".to_owned(),
        attrs: vec![
            ("xmlns:o".to_owned(), "urn:o".to_owned()),
            ("xmlns:my".to_owned(), "urn:one".to_owned()),
            ("o:version".to_owned(), "1.4".to_owned()),
        ],
        children: vec![Node::El(body)],
    };
    let at_root = in_force(&root, &[]);
    assert_eq!(at_root.get("my").map(String::as_str), Some("urn:one"));
    assert!(!at_root.contains_key("b"));
    let at_drawing = in_force(&root, &["body", "drawing"]);
    assert_eq!(at_drawing.get("my").map(String::as_str), Some("urn:two"));
    assert_eq!(at_drawing.get("b").map(String::as_str), Some("urn:b"));
    assert_eq!(in_force(&root, &["body", "nothing"]).get("b").map(String::as_str), Some("urn:b"));
    assert!(binds(&at_drawing, "b") && binds(&at_drawing, "") && binds(&at_drawing, "xml") && !binds(&at_drawing, "q"));
    let undone: Bindings = [("q".to_owned(), String::new())].into_iter().collect();
    assert!(!binds(&undone, "q"), "a prefix bound to the empty name is bound to nothing");
}

/// A kept element can be put where every prefix it does not declare itself is bound; its text carries the declarations it is given before its own attributes.
#[test]
fn a_kept_element_is_placeable_where_its_free_prefixes_are_bound_and_written_with_what_it_is_given() {
    let node = RawNode::Element(el("my:a", &[("other:k", "v")], vec![]));
    let both: Bindings = [("my".to_owned(), "urn:m".to_owned()), ("other".to_owned(), "urn:o".to_owned())].into_iter().collect();
    let one: Bindings = [("my".to_owned(), "urn:m".to_owned())].into_iter().collect();
    assert_eq!(placeable(&node, &both).map(|p| p.0), Some(true));
    assert_eq!(placeable(&node, &one).map(|p| p.0), Some(false));
    assert_eq!(placeable(&RawNode::Text(Arc::from("t")), &Bindings::new()), Some((true, 1)));
    let RawNode::Element(e) = &node else { panic!() };
    let text = element_text(e, &[("other".to_owned(), "urn:o".to_owned()), (String::new(), "urn:d".to_owned())]).unwrap();
    assert_eq!(text, r#"<my:a xmlns:other="urn:o" xmlns="urn:d" other:k="v"/>"#);
    assert_eq!(own_binding(&RawAttrs::from_pairs([("xmlns:my", "urn:m")]), "my"), Some("urn:m"));
    assert_eq!(own_binding(&RawAttrs::from_pairs([("xmlns", "urn:d")]), ""), Some("urn:d"));
    assert!(element_text(&el("a", &[("k", "\u{1}")], vec![]), &[]).is_none(), "a character XML cannot hold");
}

/// **A prefix bound where the markup is written to another namespace than it was read in is never taken as the same** (the scan's finding 2): it is declared again on the markup,
/// or, on the writer's own start tag, where a declaration would bind the writer's own names too, the markup is left out; a prefix whose namespace is not known is left out.
#[test]
fn a_prefix_bound_elsewhere_where_it_is_written_is_declared_again_or_left_out_and_never_taken_as_the_same() {
    assert_eq!(need_of(Some("urn:one"), Some("urn:one"), false), Need::Bound("urn:one".to_owned()));
    assert_eq!(need_of(Some("urn:one"), Some("urn:one"), true), Need::Bound("urn:one".to_owned()));
    assert_eq!(need_of(Some("urn:one"), Some("urn:two"), false), Need::Declare("urn:one".to_owned()));
    assert_eq!(need_of(Some("urn:one"), None, false), Need::Declare("urn:one".to_owned()));
    assert_eq!(need_of(Some("urn:one"), Some("urn:two"), true), Need::Unknown);
    assert_eq!(
        need_of(None, Some("urn:one"), false),
        Need::Unknown,
        "a binding at the place is not the one the markup was read in when that is not known"
    );
    assert_eq!(need_of(None, None, false), Need::Unknown);
}
