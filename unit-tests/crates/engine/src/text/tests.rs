use super::shown;

use crate::tally::core;

#[test]
fn a_huge_text_is_not_walked_to_its_end() {
    // Counted, not timed (a time moves with the load on the machine): the walk stops at the character that does not fit, 65 looks for 64
    // characters shown, whatever the text holds after them.
    let huge = "x".repeat(64 * 1024 * 1024);
    core::reset();
    let out = shown(&huge, 64);
    assert_eq!(out.chars().count(), 65);
    assert_eq!(core::walked(), 65, "the characters looked at");
    // And the same with escapes, which are longer than the character they stand for.
    let escapes = "\u{1b}".repeat(1_000_000);
    core::reset();
    let _ = shown(&escapes, 64);
    assert_eq!(core::walked(), 11, "ten escapes of six characters fit in 64, and the eleventh does not");
}
