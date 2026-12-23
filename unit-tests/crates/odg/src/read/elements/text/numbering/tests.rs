use diacraft_doc::Cell;
use diacraft_doc::Value;

use super::key_of;
use crate::limits::Limits;
use crate::read::Reader;
use crate::read::values::cells::SHORT_TEXT;

/// A cell holding `text` as a value of its own allocation.
fn valued(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// A cell holding the shared value of `text`, as `StyleTexts::value` makes one.
fn shared(r: &mut Reader, text: &str) -> Cell {
    Cell::constant(r.shared_value(text).unwrap())
}

#[test]
fn a_value_of_the_short_limit_is_keyed_by_what_it_says_and_a_longer_one_by_where_it_is() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let of = |len: usize, c: char| c.to_string().repeat(len);
    // Two copies of a text of the limit make one key, and the key holds the text.
    let (a, b) = (valued(&of(SHORT_TEXT, 'a')), valued(&of(SHORT_TEXT, 'a')));
    assert_eq!(key_of(&r, &[("Font", a)]), key_of(&r, &[("Font", b)]));
    assert!(key_of(&r, &[("Font", valued(&of(SHORT_TEXT, 'a')))]).contains(&of(SHORT_TEXT, 'a')));
    // A text one byte longer is a shared value: equal texts are one value and one key, and a key holds an address and not the text.
    let (a, b) = (shared(&mut r, &of(SHORT_TEXT + 1, 'a')), shared(&mut r, &of(SHORT_TEXT + 1, 'a')));
    assert_eq!(key_of(&r, &[("Font", a)]), key_of(&r, &[("Font", b)]));
    // Two texts of one length that differ are two values and two keys.
    let (a, b) = (shared(&mut r, &of(SHORT_TEXT + 1, 'a')), shared(&mut r, &of(SHORT_TEXT + 1, 'b')));
    assert_ne!(key_of(&r, &[("Font", a)]), key_of(&r, &[("Font", b.clone())]));
    assert!(!key_of(&r, &[("Font", b)]).contains(&of(SHORT_TEXT, 'b')));
    // One value shown twice is one key, whatever its length.
    let long = shared(&mut r, &of(1_000, 'c'));
    assert_eq!(key_of(&r, &[("Font", long.clone())]), key_of(&r, &[("Font", long)]));
}

/// A long text that is not a shared value is refused where the key would name it by its address (debug builds): the address of a text
/// that is freed with the cell that held it could be taken by another, and two runs would then share a row.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "not a shared value")]
fn a_long_text_that_is_not_a_shared_value_is_refused_by_a_debug_build() {
    let limits = Limits::default();
    let r = Reader::new(&limits);
    key_of(&r, &[("Font", valued(&"a".repeat(SHORT_TEXT + 1)))]);
}

/// A text of the limit, or shorter, is keyed by its content and needs no registry.
#[test]
fn a_short_text_needs_no_shared_value() {
    let limits = Limits::default();
    let r = Reader::new(&limits);
    assert!(key_of(&r, &[("Font", valued(&"a".repeat(SHORT_TEXT)))]).contains("Font="));
}
