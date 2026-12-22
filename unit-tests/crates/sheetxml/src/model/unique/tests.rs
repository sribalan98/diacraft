use super::*;
use std::cell::Cell;

fn key_of(text: &&str) -> Option<String> {
    text.strip_prefix('!').is_none().then(|| (*text).to_owned())
}

#[test]
fn items_with_keys_of_their_own_are_all_kept_with_their_keys_in_order() {
    let alone = by_key(&["b", "a", "c"], |t| key_of(&t));
    assert_eq!(alone, Alone { kept: vec![("b", "b".to_owned()), ("a", "a".to_owned()), ("c", "c".to_owned())], damaged: 0, twice: 0 });
}

#[test]
fn two_items_of_one_key_are_both_left_out_and_so_is_a_third() {
    let alone = by_key(&["a", "x", "b", "x", "x", "c"], |t| key_of(&t));
    assert_eq!(alone.kept, vec![("a", "a".to_owned()), ("b", "b".to_owned()), ("c", "c".to_owned())]);
    assert_eq!((alone.damaged, alone.twice), (0, 3));
}

#[test]
fn an_item_with_no_key_is_damaged_and_never_pairs_with_another_like_it() {
    let alone = by_key(&["!1", "a", "!2"], |t| key_of(&t));
    assert_eq!(alone.kept, vec![("a", "a".to_owned())]);
    assert_eq!((alone.damaged, alone.twice), (2, 0));
}

#[test]
fn an_empty_list_has_nothing() {
    let alone = by_key::<&str>(&[], |t| key_of(&t));
    assert_eq!(alone, Alone { kept: Vec::new(), damaged: 0, twice: 0 });
}

#[test]
fn a_key_is_made_once_for_each_item() {
    let made = Cell::new(0usize);
    let items = ["a", "b", "a", "!c"];
    let alone = by_key(&items, |t| {
        made.set(made.get() + 1);
        key_of(&t)
    });
    assert_eq!(made.get(), items.len());
    assert_eq!((alone.kept.len(), alone.damaged, alone.twice), (1, 1, 2));
}
