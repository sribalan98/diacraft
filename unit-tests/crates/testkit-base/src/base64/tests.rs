use super::*;

#[test]
fn base64_is_padded_and_broken_into_lines() {
    assert_eq!(base64(b""), "");
    assert_eq!(base64(b"M"), "TQ==");
    assert_eq!(base64(b"Ma"), "TWE=");
    assert_eq!(base64(b"Man"), "TWFu");
    assert_eq!(base64_lines(b"Man", 2, "\n"), "TW\nFu");
    assert_eq!(base64_lines(b"Man", 2, "\n    "), "TW\n    Fu");
    assert_eq!(base64_lines(b"", 2, "\n"), "");
}
