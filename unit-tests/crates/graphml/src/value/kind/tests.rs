use super::super::tests::{read, text};
use super::Kind;

#[test]
fn a_text_that_is_no_value_of_its_type_is_kept_and_told() {
    for (kind, written) in [
        ("boolean", "yes"),
        ("boolean", ""),
        ("int", "4.5"),
        ("int", "2147483648"),
        ("long", "9223372036854775808"),
        ("double", "NaN"),
        ("double", "infinity"),
        ("double", "1e999"),
        ("double", "0x10"),
        ("double", "1.5f"),
    ] {
        assert_eq!(read(kind, written), (text(written), false), "{kind} {written:?}");
    }
    assert_eq!(Kind::of("decimal"), None);
}
