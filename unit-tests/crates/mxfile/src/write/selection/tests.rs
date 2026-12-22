use super::*;

fn rect(id: &str, label: &str) -> Cell {
    Cell {
        id: id.to_owned(),
        parent: "1".to_owned(),
        label: label.to_owned(),
        style: vec![("rounded", "0".to_owned()), ("whiteSpace", "wrap".to_owned())],
        link: None,
        shape: Shape::Vertex { x: 40.0, y: 40.0, width: 120.0, height: 60.0 },
    }
}

#[test]
fn v2s_model_is_written_as_the_spec_writes_it_but_for_its_style() {
    let xml = write_model(&[rect("2", "Alpha")], 1 << 20).unwrap();
    assert_eq!(
        xml,
        r#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="Alpha" style="rounded=0;whiteSpace=wrap;" vertex="1" parent="1"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell></root></mxGraphModel>"#
    );
    let encoded = encode_component(&xml, 1 << 20).unwrap();
    assert!(encoded.starts_with("%3CmxGraphModel%3E%3Croot%3E"), "{encoded}");
    assert_eq!(crate::decode::uri_decode(encoded.as_bytes()).unwrap(), xml);
}

#[test]
fn values_are_escaped_and_what_xml_cannot_hold_is_left_out() {
    let mut cell = rect("a\"<", "x & <y>\n\"z\"\u{1}\t");
    cell.link = Some("https://e.x/?a=1&b=2".to_owned());
    let xml = write_model(&[cell], 1 << 20).unwrap();
    assert!(
        xml.contains(r#"<UserObject label="x &amp; &lt;y&gt;&#xa;&quot;z&quot;&#x9;" link="https://e.x/?a=1&amp;b=2" id="a&quot;&lt;">"#),
        "{xml}"
    );
    let read = crate::read(xml.as_bytes(), &crate::Limits::default());
    assert!(read.is_ok(), "{read:?}");
}

#[test]
fn numbers_are_finite_hundredths() {
    for (n, text) in
        [(0.0, "0"), (-0.001, "0"), (1.5, "1.5"), (2.0 / 3.0, "0.67"), (-12.345, "-12.35"), (f64::NAN, "0"), (f64::INFINITY, "0"), (1e6, "1000000")]
    {
        assert_eq!(number(n), text, "{n}");
    }
}

/// CodeRabbit s3-04 #13: `n * 100.0` of a finite number past about 1.8e306 is infinite, and `inf` was written.
#[test]
fn a_number_whose_rounding_overflows_is_never_written_as_inf() {
    for n in [f64::MAX, f64::MIN, 1e307, -1e307, 1e305] {
        for text in [number(n), share(n)] {
            assert!(text.parse::<f64>().is_ok_and(f64::is_finite), "{n}: {text}");
        }
    }
}

#[test]
fn a_style_never_holds_its_own_separators_inside_a_value() {
    assert_eq!(style(&[("fontFamily", "a;b=c".to_owned()), ("group", String::new())]), "fontFamily=ab=c;group;");
}

#[test]
fn the_length_of_an_escaped_value_is_measured_without_writing_it() {
    for value in ["", "plain", "&<>\"'", "a\nb\rc\td", "\u{0}\u{1}\u{FFFE}é€\u{10000}"] {
        let mut out = String::new();
        escape(&mut out, value);
        assert_eq!(escaped_len(value), out.len(), "{value:?}");
    }
}

#[test]
fn caps_are_held_before_the_text_is() {
    let cells: Vec<Cell> = (0..10).map(|i| rect(&i.to_string(), "label")).collect();
    let full = write_model(&cells, 1 << 20).unwrap();
    assert_eq!(write_model(&cells, full.len()).unwrap(), full);
    assert_eq!(write_model(&cells, full.len() - 1), Err(WriteError::TooLarge(full.len() - 1)));
    let encoded = encode_component(&full, 1 << 20).unwrap();
    assert!(encode_component(&full, encoded.len()).is_ok());
    assert_eq!(encode_component(&full, encoded.len() - 1), Err(WriteError::TooLarge(encoded.len() - 1)));
    let too_many = vec![rect("x", ""); MAX_CELLS + 1];
    assert_eq!(write_model(&too_many, usize::MAX), Err(WriteError::TooManyCells(MAX_CELLS + 1)));
}

#[test]
fn encoding_is_encode_uri_component() {
    assert_eq!(encode_component("A-z_0.!~*'() <é>", 100).unwrap(), "A-z_0.!~*'()%20%3C%C3%A9%3E");
}

#[test]
fn a_label_place_along_the_path_is_written_as_a_share_and_a_distance_as_a_hundredth() {
    let label = Cell {
        id: "l".to_owned(),
        parent: "e".to_owned(),
        label: String::new(),
        style: Vec::new(),
        link: None,
        shape: Shape::Label { x: 0.123_46, y: 10.006, offset: (0.0, 0.0), size: (0.0, 0.0) },
    };
    let xml = write_model(&[label], 1 << 20).unwrap();
    assert!(xml.contains(r#"<mxGeometry x="0.1235" y="10.01" relative="1""#), "{xml}");
}

#[test]
fn edges_carry_their_ends_and_points() {
    let edge = Cell {
        id: "e".to_owned(),
        parent: "1".to_owned(),
        label: String::new(),
        style: vec![("edgeStyle", "orthogonalEdgeStyle".to_owned())],
        link: None,
        shape: Shape::Edge {
            source: Some("2".to_owned()),
            target: None,
            source_point: (1.0, 2.0),
            target_point: (3.0, 4.0),
            points: vec![(5.0, 6.0)],
        },
    };
    let xml = write_model(&[rect("2", "A"), edge], 1 << 20).unwrap();
    assert!(xml.contains(r#"<mxCell id="e" value="" style="edgeStyle=orthogonalEdgeStyle;" edge="1" parent="1" source="2"><mxGeometry relative="1" as="geometry"><mxPoint x="1" y="2" as="sourcePoint"/><mxPoint x="3" y="4" as="targetPoint"/><Array as="points"><mxPoint x="5" y="6"/></Array></mxGeometry></mxCell>"#), "{xml}");
}
