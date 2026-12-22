use super::*;

/// A VSDX property type is the nearest ODF one: strings are strings, numbers floats, truth values booleans, any other a string (which holds its text exactly), in any case.
#[test]
fn a_vsdx_type_is_the_nearest_odf_type() {
    for (vsdx, odf) in [
        ("lpwstr", "string"),
        ("LPSTR", "string"),
        ("i4", "float"),
        ("R8", "float"),
        ("decimal", "float"),
        ("bool", "boolean"),
        ("Boolean", "boolean"),
        ("filetime", "date"),
        ("", "string"),
        ("anything else", "string"),
    ] {
        assert_eq!(odf_type(vsdx), odf, "{vsdx}");
    }
}

/// An ODF property is as it is; a VSDX one is an ODF one with its name and value, the nearest type and none of VSDX's attributes; and the properties after it are the same but for
/// the user-defined ones.
#[test]
fn a_property_a_read_gives_back_is_what_was_written() {
    let vsdx = CustomProp {
        format: Format::Vsdx,
        name: Arc::from("Count"),
        value_type: Arc::from("i4"),
        value: Arc::from("7"),
        raw: diacraft_doc::RawAttrs::from_pairs([("fmtid", "{x}"), ("pid", "2")]),
    };
    let odf = CustomProp { format: Format::Odf, ..vsdx.clone() };
    assert_eq!(odf_custom(&odf), odf, "an ODF property is as it is");
    let back = odf_custom(&vsdx);
    assert_eq!((back.format, &*back.name, &*back.value_type, &*back.value, back.raw.is_empty()), (Format::Odf, "Count", "float", "7", true));
    let props = DocProps { subject: Some(Arc::from("s")), custom: vec![vsdx, odf.clone()], ..DocProps::default() };
    let after = odf_props(&props);
    assert_eq!(after.subject, props.subject);
    assert_eq!(after.custom, [back, odf]);
    assert_eq!(odf_props(&after), after, "what a read gives back is a fixed point");
}

/// The generator is found by the prefix the root binds to the meta namespace, and by it alone.
#[test]
fn a_generator_is_told_by_the_prefix_the_root_binds() {
    let element =
        |name: &str| RawNode::Element(diacraft_doc::RawElement { name: Arc::from(name), attrs: diacraft_doc::RawAttrs::new(), children: Vec::new() });
    let generator = element("m:generator");
    assert!(is_generator(&generator, &["m"]));
    assert!(!is_generator(&generator, &["meta"]), "another prefix");
    assert!(!is_generator(&RawNode::Text(Arc::from("m:generator")), &["m"]), "a text is no element");
    assert!(!is_generator(&element("m:title"), &["m"]));
    assert!(!is_generator(&element("generator"), &["m"]), "no prefix is no namespace");
}
