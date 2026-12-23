use super::*;
use diacraft_doc::RawAttrs;

#[test]
fn a_property_holder_uses_the_nearest_declaration_within_the_step_budget() {
    let style = crate::write::markup::scan::STYLE_URI;
    let root = Bindings::from([(String::new(), style.to_owned())]);
    let parent = Bindings::from([(String::new(), "urn:foreign".to_owned())]);
    let mut element = RawElement { name: "text-properties".into(), attrs: RawAttrs::new(), children: Vec::new() };
    let mut work = crate::write::WriteWork { step_cap: 2, ..Default::default() };
    assert_eq!(style_holder(&element, [&parent, &root], &mut work).unwrap(), None);
    element.attrs = RawAttrs::from_pairs([("unused", "keep"), ("xmlns", style)]);
    assert_eq!(style_holder(&element, [&parent, &root], &mut work).unwrap(), Some("text-properties"));
    assert_eq!(work.steps_used(), 2);
    let mut tight = crate::write::WriteWork { step_cap: 1, ..Default::default() };
    assert!(matches!(style_holder(&element, [&parent, &root], &mut tight), Err(WriteError::Limit { max: 1, .. })));
}

/// A picture is written under the entry it was read from only when that is a plain relative name of a package: no `.` or `..`, no backslash, no control character, none of the
/// entries the writer makes itself.
#[test]
fn an_entry_name_is_one_a_package_of_ours_is_written_with_only_when_it_is_a_plain_relative_one() {
    for good in ["Pictures/a.png", "ObjectReplacements/Object 1", "a", "Pictures/a b.png", "Pictures/.hidden"] {
        assert!(entry_name_ok(good), "{good}");
    }
    for bad in [
        "",
        "/Pictures/a.png",
        "Pictures/../a.png",
        "./a.png",
        "Pictures//a.png",
        "Pictures/",
        "a\\b",
        "a\u{1}b",
        "mimetype",
        "content.xml",
        "META-INF/manifest.xml",
        "DiaCraft/document.xml",
        // The name a picture of a flat drawing has: no entry of any package, so the writer names the entry itself.
        "office:binary-data",
        &"a".repeat(1025),
    ] {
        assert!(!entry_name_ok(bad), "{bad:?}");
    }
    assert_eq!(crate::package::picturetype::INLINE_PART, "office:binary-data");
}

/// A connector's `draw:type` as written says what the route cells say when the reader's map of it gives them: the same map as `read::connectors::route_cells`.
#[test]
fn a_type_the_file_wrote_agrees_with_the_route_cells_the_reader_gave_it() {
    for (held, cells) in [
        (None, (Some(1.0), Some(1.0))),
        (Some("standard"), (Some(1.0), Some(1.0))),
        (Some("line"), (Some(2.0), Some(1.0))),
        (Some("lines"), (Some(2.0), Some(1.0))),
        (Some("curve"), (Some(1.0), Some(2.0))),
        (Some("a type the standard does not define"), (Some(1.0), Some(1.0))),
    ] {
        assert!(type_agrees(held, cells), "{held:?} {cells:?}");
    }
    assert!(!type_agrees(Some("line"), (Some(1.0), Some(1.0))), "the cells were edited");
    assert!(!type_agrees(None, (Some(2.0), Some(1.0))), "a type the file did not write, a route kind the cells now say");
    assert!(!type_agrees(Some("curve"), (None, None)));
    assert!(type_agrees(None, (None, None)), "a connector with no route cells says none");
}

/// The route kind a connector's `draw:type` gives the reader's cells (the writer carries the model's cells against it): the standard's three, and the default for any other
/// type or none.
#[test]
fn the_route_cells_a_type_gives_are_the_readers() {
    assert_eq!(route_of_type(None), (1.0, 1.0));
    assert_eq!(route_of_type(Some("standard")), (1.0, 1.0));
    assert_eq!(route_of_type(Some("line")), (2.0, 1.0));
    assert_eq!(route_of_type(Some("lines")), (2.0, 1.0));
    assert_eq!(route_of_type(Some("curve")), (1.0, 2.0));
    assert_eq!(route_of_type(Some("a type the standard does not define")), (1.0, 1.0));
    assert_eq!(route_of_type(Some("")), (1.0, 1.0));
}

/// The names an attribute is written under: a qualified name of one of the five prefixes, and no other.
#[test]
fn an_attribute_name_is_written_only_when_it_is_a_qualified_name_under_a_prefix_the_writer_has() {
    assert_eq!(attr_ns("svg:x"), Some((Ns::Svg, "x")));
    assert_eq!(attr_ns("draw:kind"), Some((Ns::Draw, "kind")));
    for bad in ["x", "other:x", "svg:", ":x", "svg:x y", "svg:x\"", "svg:a:b", "svg:x>", "svg:x=\"1\" y", "xmlns:svg"] {
        assert_eq!(attr_ns(bad), None, "{bad:?}");
    }
}
