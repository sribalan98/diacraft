use std::collections::HashSet;

use diacraft_doc::{Shape, Sheet};

use super::super::super::tests::{group, list_of};
use super::*;

/// The address of a shape's sheet, as [`Walk::sheets`] holds it.
fn address(sheet: &Sheet) -> usize {
    std::ptr::from_ref(sheet).addr()
}

#[test]
fn the_shapes_of_a_list_are_looked_at_a_list_at_a_time_the_members_of_the_last_group_first() {
    // Group 1 holds 3 and group 2 holds 4: the list's own shapes come first, then the members of group 2, then those of group 1.
    let list = list_of(vec![group(1, vec![Shape::new(3)]), group(2, vec![Shape::new(4)])]);
    // A shape with an empty sheet costs three steps, so nine steps look at three of the four shapes.
    let mut walk = Walk { classes: Classes::default(), steps: MAX_STEPS - 9, sheets: HashSet::new() };
    assert_eq!(walk.shapes(&list), Err(TOO_BIG));
    assert_eq!(walk.steps, MAX_STEPS + 2, "the fourth shape is refused at its first step");
    let first = list.get(0).unwrap();
    let second = list.get(1).unwrap();
    let looked: HashSet<usize> =
        [&first.sheet, &second.sheet, &second.children.get(0).unwrap().sheet].into_iter().map(|sheet| address(sheet)).collect();
    assert_eq!(walk.sheets, looked);
}

#[test]
fn every_shape_of_a_tree_is_counted_three_steps() {
    let list = list_of(vec![group(1, vec![Shape::new(3)]), group(2, vec![Shape::new(4)])]);
    let mut walk = Walk { classes: Classes::default(), steps: 0, sheets: HashSet::new() };
    assert_eq!(walk.shapes(&list), Ok(()));
    assert_eq!((walk.steps, walk.sheets.len()), (12, 4));
}
