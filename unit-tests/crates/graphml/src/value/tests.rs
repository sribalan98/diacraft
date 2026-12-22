use std::sync::Arc;

use diacraft_color::Rgba;

use super::{Kind, Value, colour, coordinate, flag, real, typed};

pub(super) fn read(kind: &str, text: &str) -> (Value, bool) {
    typed(Kind::of(kind).unwrap(), Arc::from(text))
}

pub(super) fn text(text: &str) -> Value {
    Value::Text(Arc::from(text))
}

#[test]
fn each_type_reads_its_own_forms_without_the_white_space_round_them() {
    let cases = [
        ("boolean", " TRUE\n", Value::Boolean(true)),
        ("boolean", "0", Value::Boolean(false)),
        ("int", " 42 ", Value::Number(42.0)),
        ("int", "+2147483647", Value::Number(2_147_483_647.0)),
        ("int", "-2147483648", Value::Number(-2_147_483_648.0)),
        ("long", "-9007199254740992", Value::Number(-9_007_199_254_740_992.0)),
        ("long", " 9007199254740993 ", text("9007199254740993")),
        ("long", "-9223372036854775808", text("-9223372036854775808")),
        ("double", "1.5e0", Value::Number(1.5)),
        ("float", ".5", Value::Number(0.5)),
        ("string", "  kept as written\n", text("  kept as written\n")),
    ];
    for (kind, written, wanted) in cases {
        assert_eq!(read(kind, written), (wanted, true), "{kind} {written:?}");
    }
}

#[test]
fn a_colour_is_a_hash_and_three_or_four_pairs_of_digits() {
    assert_eq!(colour("#abCDef"), Some(Rgba::rgb(0xAB, 0xCD, 0xEF)));
    assert_eq!(colour(" #11223380 "), Some(Rgba::rgba(0x11, 0x22, 0x33, 0x80)));
    for bad in ["", "#", "112233", "#FFF", "#12345", "#1234567", "#GG0000", "##12345", "# abc  ", "#+12345", "#\u{e9}\u{e9}\u{e9}"] {
        assert_eq!(colour(bad), None, "{bad:?}");
    }
}

#[test]
fn numbers_and_flags_of_a_look() {
    assert_eq!(coordinate(" -720000 "), Some(-720_000.0));
    for bad in ["720000.5", "NaN", "inf", "", "1,5", "1e400"] {
        assert_eq!(coordinate(bad), None, "{bad:?}");
    }
    assert_eq!(real("1e-400"), Some(0.0));
    assert_eq!([flag("true"), flag(" 0 "), flag("TRUE"), flag("")], [Some(true), Some(false), None, None]);
}
