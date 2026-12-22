use super::super::*;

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
