use super::super::*;

/// The stamps of one shape named `Box A`, pinned as an independent implementation of the fields makes them: a file that holds one of them reads the same.
#[test]
fn the_stamps_of_a_shape_read_the_same_as_a_file_holds_them() {
    let name = name_fp(Some("Box A"));
    let outline = outline_fp(&crate::ext::fingerprint::tests::custom("M 0 0 Z N"));
    for (stamp, text) in [
        (vsdx_fp(name, Some(outline)), "480d3635cf348ed9"),
        (vsdx_fp(name, None), "3595f5ab9ed85bb0"),
        (plain_format_fp(8), "5cd56ee4646b38d3"),
        (picture_fp(Some(b"\x89PNG\r\n\x1a\nIHDR")), "6c0a9969906e1dc9"),
    ] {
        assert_eq!(stamp.text(), text);
        assert_eq!(Fp::parse(text), Some(stamp));
    }
}

/// A fingerprint is 16 lowercase hexadecimal digits and nothing else.
#[test]
fn a_fingerprint_is_sixteen_lowercase_hexadecimal_digits() {
    let fp = text_fp("Hello");
    assert_eq!(Fp::parse(&fp.text()), Some(fp));
    for bad in [
        "",
        "0",
        "0123456789abcde",
        "0123456789abcdef0",
        "0123456789ABCDEF",
        "0123456789abcdeg",
        " 123456789abcdef",
        "0123456789abcde\n",
        "+123456789abcdef",
    ] {
        assert_eq!(Fp::parse(bad), None, "{bad:?}");
    }
    assert_eq!(Fp::parse("0000000000000000").map(Fp::text).as_deref(), Some("0000000000000000"));
}
