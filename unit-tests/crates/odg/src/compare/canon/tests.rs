use super::*;

#[test]
fn each_package_may_inflate_to_half_of_what_a_comparison_holds_and_no_more_than_its_own_limit() {
    let default = Limits::default();
    assert!(default.container.max_package_bytes > MAX_COMPARE_BYTES / 2, "the default package cap is above half of a comparison's bytes");
    assert_eq!(halved(&default).container.max_package_bytes, MAX_COMPARE_BYTES / 2);
    let mut small = Limits::default();
    small.container.max_package_bytes = 1_000;
    assert_eq!(halved(&small).container.max_package_bytes, 1_000, "a lower limit of the caller's stays");
    // Nothing else is changed.
    assert_eq!(halved(&default).container.max_part_bytes, default.container.max_part_bytes);
    assert_eq!(halved(&default).max_xml_bytes, default.max_xml_bytes);
}

#[test]
fn a_tree_of_the_flat_path_holds_the_least_of_the_three_item_limits() {
    let mut limits = Limits::default();
    assert_eq!(most_items(&limits), MAX_COMPARE_ITEMS.min(limits.max_read_xml_nodes).min(limits.container.xml.max_nodes));
    limits.container.xml.max_nodes = 700;
    assert_eq!(most_items(&limits), 700);
    limits.container.xml.max_nodes = 9_000_000;
    limits.max_read_xml_nodes = 600;
    assert_eq!(most_items(&limits), 600);
    limits.max_read_xml_nodes = 9_000_000;
    assert_eq!(most_items(&limits), MAX_COMPARE_ITEMS);
}

#[test]
fn what_the_container_refuses_is_said_as_this_crate_says_it() {
    let xml = XmlError::TooManyNodes { limit: 5 };
    match canon_error(CanonError::Xml { part: "content.xml".to_owned(), error: xml.clone() }) {
        OdgError::Xml { part, error } => assert_eq!((part.as_str(), error), ("content.xml", xml)),
        other => panic!("{other:?}"),
    }
    match canon_error(CanonError::TooLarge { bytes: 9, limit: 5 }) {
        OdgError::Limit { kind, max } => assert_eq!((kind, max), (LimitKind::XmlBytes, 5)),
        other => panic!("{other:?}"),
    }
    match canon_error(CanonError::Values { part: "styles.xml".to_owned(), limit: 7 }) {
        OdgError::Xml { part, error } => assert_eq!((part.as_str(), error), ("styles.xml", XmlError::AttributeTooLarge { limit: 7 })),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_picture_walk_goes_no_deeper_than_the_parsers_ceiling() {
    let chain = |levels: usize| {
        let mut el = El { name: "leaf".to_owned(), attrs: Vec::new(), children: Vec::new() };
        for _ in 1..levels {
            el = El { name: "x".to_owned(), attrs: Vec::new(), children: vec![Node::El(el)] };
        }
        el
    };
    let walk = |levels: usize| {
        let (mut added, mut work) = (Added { left: 1_000, max: 1_000 }, Work::default());
        let mut pictures = Pictures { package: None, added: &mut added };
        pictures_of(&mut chain(levels), 0, &mut Scopes::default(), &mut pictures, &mut work)
    };
    assert!(walk(XML_DEPTH_CEILING + 1).is_ok(), "the deepest element of 513 levels is at depth 512, which is the ceiling");
    assert!(matches!(walk(XML_DEPTH_CEILING + 2), Err(OdgError::Xml { error: XmlError::TooDeep { limit: XML_DEPTH_CEILING }, .. })));
}

#[test]
fn what_a_media_type_says_is_xml() {
    for xml in [
        "text/xml",
        "application/xml",
        "application/rdf+xml",
        "TEXT/XML",
        " text/xml ; charset=utf-8",
        "application/vnd.oasis.opendocument.graphics+xml",
    ] {
        assert!(media_is_xml(xml), "{xml}");
    }
    for other in ["image/svg+xml", "IMAGE/SVG+XML", "image/png", "application/octet-stream", "", "text/plain", "application/xmlx"] {
        assert!(!media_is_xml(other), "{other}");
    }
}

#[test]
fn the_length_list_names_each_attribute_under_both_uris_and_no_count_or_name() {
    assert_eq!(
        LENGTH_ATTRIBUTES.len(),
        70,
        "29 attributes: 14 of `svg` and 14 of `fo` under two URIs each, and two of `draw` for the markers; 12 more of the percentages and the dash's lengths"
    );
    let mut seen = HashSet::new();
    for n in LENGTH_ATTRIBUTES {
        assert!(seen.insert((n.ns, n.local)), "{} {} twice", n.ns, n.local);
        let twin = match n.ns {
            FO => Some(FO_W3C),
            FO_W3C => Some(FO),
            SVG => Some(SVG_W3C),
            SVG_W3C => Some(SVG),
            DRAW | STYLE => None,
            other => panic!("{other} is no namespace of a length attribute"),
        };
        if let Some(twin) = twin {
            assert!(LENGTH_ATTRIBUTES.iter().any(|m| m.ns == twin && m.local == n.local), "{} has no twin under {twin}", n.local);
        }
    }
    // Names, ids, counts and indexes are never lengths: `007` is not `7`.
    for text in
        ["c", "name", "id", "z-index", "level", "corners", "dots1", "start-angle", "end-angle", "viewBox", "d", "points", "transform", "padding"]
    {
        assert!(LENGTH_ATTRIBUTES.iter().all(|n| n.local != text), "{text} is not a length");
    }
    // The percentages of the notes are on it (a percentage is a decimal number and `%`: `75%` is `75.0%`), but for a stroke's opacity, which is a number or a
    // percentage and is read as a number.
    for text in [
        "opacity",
        "shadow-opacity",
        "text-scale",
        "text-position",
        "start-intensity",
        "end-intensity",
        "border",
        "cx",
        "cy",
        "dots1-length",
        "distance",
    ] {
        assert!(LENGTH_ATTRIBUTES.iter().any(|n| n.local == text), "{text} is a percentage");
    }
    assert!(LENGTH_ATTRIBUTES.iter().all(|n| n.local != "stroke-opacity"));
    assert_eq!(NUMBER_ATTRIBUTES.iter().map(|n| n.local).collect::<Vec<_>>(), ["stroke-opacity", "stroke-opacity"]);
    assert!(NUMBER_ATTRIBUTES.iter().all(|n| !LENGTH_ATTRIBUTES.contains(n)), "an attribute is read one way");
}

#[test]
fn the_paragraph_and_mixed_content_lists_are_disjoint_and_are_the_rules() {
    assert_eq!(PARAGRAPH_ELEMENTS.iter().map(|n| n.local).collect::<Vec<_>>(), ["p", "h", "span"]);
    assert!(PARAGRAPH_ELEMENTS.iter().all(|n| n.ns == ODF_TEXT_NAMESPACE));
    // An element is a paragraph or it is mixed content that is none: a paragraph's white space is ODF's rule, and the rest's is exact.
    assert!(EXACT_INLINE.iter().all(|n| n.ns == ODF_TEXT_NAMESPACE && !PARAGRAPH_ELEMENTS.iter().any(|p| p == n)));
    assert_eq!(CANON_RULES.paragraphs, PARAGRAPH_ELEMENTS);
    assert_eq!(CANON_RULES.exact_text, EXACT_INLINE);
    assert_eq!(CANON_RULES.lengths, LENGTH_ATTRIBUTES);
    // Lengths are read as ODF reads them; the looser numbers are the stroke's opacity alone.
    assert_eq!(CANON_RULES.numbers, NUMBER_ATTRIBUTES);
}

#[test]
fn a_flat_roots_own_attribute_is_renamed_when_it_starts_like_a_marker_or_like_a_rename_and_in_no_other_case() {
    // The markers a package's joined root has, and the names a rename is given, start as the renaming looks for.
    assert!(ROOT_ATTRIBUTE_MARKER.starts_with(MARKER_START) && NAME_CLASH_MARKER.starts_with(MARKER_START));
    assert!(OWN_ATTRIBUTE_PREFIX.starts_with("flat-"));
    for key in [
        "part-root-attribute-0",
        "part-name-clash-0",
        "part-root-attribute-17",
        "part-x",
        "part-",
        "flat-x",
        "flat-part-x",
        "flat-",
        "flat-part-root-attribute-0",
    ] {
        assert!(starts_like_a_marker(key), "{key}");
    }
    for key in [
        "",
        "part",
        "flat",
        "x",
        "xmlns",
        "xmlns:part-x",
        "Part-x",
        "FLAT-x",
        "a-part-x",
        "office:version",
        "part-x:y",
        "flat-x:y",
        "part-ns:thing",
        ":part-x",
    ] {
        assert!(!starts_like_a_marker(key), "{key}");
    }
    // The renaming is one-to-one over any names: what is renamed starts `flat-`, so it is never a name that is not renamed or a marker, and two names that are
    // renamed stay two.
    let renamed = |key: &str| if starts_like_a_marker(key) { format!("{OWN_ATTRIBUTE_PREFIX}{key}") } else { key.to_owned() };
    let names = [
        "part-x",
        "flat-part-x",
        "flat-flat-part-x",
        "flat-x",
        "flat-flat-x",
        "x",
        "part-",
        "flat-",
        "part-root-attribute-0",
        "flat-part-root-attribute-0",
    ];
    let mut seen = HashSet::new();
    for key in names {
        let name = renamed(key);
        assert!(seen.insert(name.clone()), "{key} became {name}, which another name became too");
        assert!(!name.starts_with(MARKER_START), "{key} became {name}, which could be a marker");
    }
}

#[test]
fn each_child_of_has_one_place_in_a_package() {
    assert_eq!(rank_in_part("meta.xml", "meta"), Some(0));
    assert_eq!(rank_in_part("settings.xml", "settings"), Some(1));
    assert_eq!(rank_in_part("content.xml", "scripts"), Some(2));
    assert_eq!(rank_in_part("content.xml", "body"), Some(7));
    assert_eq!(rank_in_part("styles.xml", "styles"), Some(4));
    assert_eq!(rank_in_part("styles.xml", "master-styles"), Some(6));
    assert_eq!(rank_in_part("styles.xml", "automatic-styles"), Some(AUTOMATIC));
    assert_eq!(rank_in_part("content.xml", "font-face-decls"), Some(FONTS));
    // A child in the part of another kind is no child of that part.
    assert_eq!(rank_in_part("content.xml", "styles"), None);
    assert_eq!(rank_in_part("styles.xml", "body"), None);
    assert_eq!(rank_in_part("meta.xml", "body"), None);
    assert_eq!(rank_in_part("content.xml", "other"), None);
}
