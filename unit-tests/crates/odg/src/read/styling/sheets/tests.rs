use std::rc::Rc;

use super::Tab;
use super::same_tabs;
use crate::read::values::units::{LenUnit, Length};

/// A list of two stops, of its own allocation.
fn list() -> Rc<[Tab]> {
    Rc::from(vec![
        Tab { position: Length { inches: 1.0, unit: LenUnit::In }, alignment: 0 },
        Tab { position: Length { inches: 2.0, unit: LenUnit::In }, alignment: 2 },
    ])
}

#[test]
fn tab_lists_are_the_same_only_when_they_are_the_same_list() {
    let (a, b) = (list(), list());
    assert!(same_tabs(Some(&a), Some(&Rc::clone(&a))));
    // Equal stops in two lists are two lists. The styles that hold them hold one (`Reader::shared_tabs`), so a pair never meets this; a
    // walk of the stops to tell would be the cost of 2,048 of them for each pair, and is not made.
    assert!(!same_tabs(Some(&a), Some(&b)));
    assert!(!same_tabs(Some(&a), None));
    assert!(!same_tabs(None, Some(&a)));
    // No stops on either side give no stops, whether or not they are called the same.
    assert!(!same_tabs(None, None));
}
