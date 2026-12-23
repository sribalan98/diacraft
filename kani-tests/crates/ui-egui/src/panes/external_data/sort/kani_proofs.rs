//! Kani harnesses of how Arrange by compares two rows' keys ([`compare`]). A sort needs a total order: were it not one, `sort_by` could put
//! the rows in an order that depends on where they started, or panic.
//!
//! **Not proved here:** that the keys compare as a total order (reflexive, antisymmetric, transitive). Kani 0.68 compares a `Key::Text` with itself
//! wrongly (the real code answers Equal, and `String`'s own comparison of the same texts passes): a modelling fault. The unit tests hold the order.

use std::cmp::Ordering;

use super::{Key, compare};

/// Any key: a blank, any number (`f64`, NaN and -0 included, `total_cmp`), or one of three texts in lower case, two of which share a beginning,
/// picked by a symbolic index: texts of symbolic characters run out of the solver's reach, and `String`'s order is the standard library's.
fn any_key() -> Key {
    match kani::any::<u8>() {
        0 => Key::Blank,
        1 => Key::Text(String::from("a")),
        2 => Key::Text(String::from("ab")),
        3 => Key::Text(String::from("b")),
        _ => Key::Number(kani::any()),
    }
}

/// A blank key is after every other key, ascending or descending, and equal to a blank.
#[kani::proof]
#[kani::unwind(4)]
fn a_blank_cell_comes_last_whichever_way() {
    let key = any_key();
    let ascending: bool = kani::any();
    assert_eq!(compare(&Key::Blank, &Key::Blank, ascending), Ordering::Equal);
    if !matches!(key, Key::Blank) {
        assert_eq!(compare(&Key::Blank, &key, ascending), Ordering::Greater);
        assert_eq!(compare(&key, &Key::Blank, ascending), Ordering::Less);
    }
    kani::cover!(matches!(key, Key::Number(_)) & !ascending, "a number before a blank, descending");
    kani::cover!(matches!(key, Key::Text(_)) & ascending, "a text before a blank, ascending");
}

/// Between two keys that are not blank, descending is the reverse of ascending.
#[kani::proof]
#[kani::unwind(4)]
fn the_other_way_reverses_the_order_of_values() {
    let (a, b) = (any_key(), any_key());
    kani::assume(!matches!(a, Key::Blank) & !matches!(b, Key::Blank));
    assert_eq!(compare(&a, &b, false), compare(&a, &b, true).reverse());
    kani::cover!(compare(&a, &b, true) == Ordering::Less, "a before b ascending");
    kani::cover!(compare(&a, &b, true) == Ordering::Equal, "a and b equal");
}
