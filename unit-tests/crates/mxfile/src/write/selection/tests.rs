use super::*;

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
fn an_encoding_past_its_cap_is_refused_before_it_is_held() {
    let text = r#"<mxCell id="2" value="label"/>"#;
    let encoded = encode_component(text, 1 << 20).unwrap();
    assert!(encode_component(text, encoded.len()).is_ok());
    assert_eq!(encode_component(text, encoded.len() - 1), Err(WriteError::TooLarge(encoded.len() - 1)));
}

#[test]
fn encoding_is_encode_uri_component() {
    assert_eq!(encode_component("A-z_0.!~*'() <é>", 100).unwrap(), "A-z_0.!~*'()%20%3C%C3%A9%3E");
}
