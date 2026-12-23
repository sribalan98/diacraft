//! The field's lengths and angles: what is typed, what is shown, and back.

use super::super::*;
use super::*;

use super::super::tests::len;

#[test]
fn what_cannot_be_worked_out_is_refused_in_words() {
    for bad in [
        "",
        "   ",
        "abc",
        "3 parsecs",
        "3 in in",
        "in 3",
        "3 +",
        "* 3",
        "(3",
        "3)",
        "3 in * 2 in",
        "3 / 0",
        "3 / 2 in",
        "1 ft, 5 in",
        "1,5",
        "1;5",
        "5 deg",
        "1e400",
        "3 ?",
        "..",
    ] {
        let e = len(bad).unwrap_err();
        assert!(!e.is_empty(), "{bad:?}");
    }
    assert!(len(&"1".repeat(MAX_CHARS + 1)).unwrap_err().contains("characters"));
    let deep = format!("{}1{}", "(".repeat(MAX_DEPTH + 4), ")".repeat(MAX_DEPTH + 4));
    assert!(len(&deep).unwrap_err().contains("deep"));
}
