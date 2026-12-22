use std::sync::Arc;

use diacraft_doc::{Page, Shape};

use super::*;

fn group(id: u32, members: Vec<Shape>) -> Shape {
    let mut g = Shape::new(id);
    g.children = ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    g
}

/// 1, group 2 holding 3 and group 4 (holding 5), then 6, then a second 3 at the top level.
fn document() -> Document {
    let mut doc = Document::empty();
    let mut page = Page::new(1, "P");
    let shapes = vec![Shape::new(1), group(2, vec![Shape::new(3), group(4, vec![Shape::new(5)])]), Shape::new(6), Shape::new(3)];
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc.pages.push(Arc::new(page));
    doc
}

#[test]
fn a_scan_finds_the_first_shape_in_document_order_and_counts_them_all() {
    let doc = document();
    let wanted: HashSet<u32> = [3, 5, 6, 99].into_iter().collect();
    let scan = scan(&doc, 1, &wanted).unwrap();
    assert_eq!((scan.highest, scan.count), (6, 7));
    assert_eq!(scan.found.get(&3).unwrap().path, [1, 0], "the member of the group, which comes before the shape at the top level");
    assert_eq!(scan.found.get(&5).unwrap().path, [1, 1, 0]);
    assert_eq!(scan.found.get(&6).unwrap().path, [2]);
    assert!(!scan.found.contains_key(&99));
    // It is the shape `find_shape` gives.
    for id in [3, 5, 6] {
        assert_eq!(doc.find_shape(Owner::Page(1), id).unwrap(), *scan.found.get(&id).unwrap());
    }
    assert!(super::scan(&doc, 7, &wanted).is_err(), "a page that is not there");
}

#[test]
fn find_named_gives_the_first_shape_with_each_id_and_stops_at_the_last_one_found() {
    let doc = document();
    let wanted: HashSet<u32> = [3, 1].into_iter().collect();
    crate::tally::draw::reset();
    let found = find_named(&doc, 1, &wanted).unwrap();
    assert_eq!(found.get(&3).unwrap().path, [1, 0], "the member of the group, which comes before the shape at the top level");
    assert_eq!(found.get(&1).unwrap().path, [0]);
    // They are the shapes `find_shape` gives.
    for id in [3, 1] {
        assert_eq!(doc.find_shape(Owner::Page(1), id).unwrap(), *found.get(&id).unwrap());
    }
    // The shapes are 1, 2, 3 (in the group), 4, 5, 6 and the second 3: it stops at the 3 in the group, the third shape, and goes no further.
    assert_eq!(crate::tally::draw::nodes_walked(), 3);
    // An `ID` that is not there is left out, and the walk then goes to the end of the page.
    crate::tally::draw::reset();
    let wanted: HashSet<u32> = [6, 99].into_iter().collect();
    let found = find_named(&doc, 1, &wanted).unwrap();
    assert_eq!((found.len(), found.contains_key(&6)), (1, true));
    assert_eq!(crate::tally::draw::nodes_walked(), 7, "every shape of the page");
    // No `ID` wanted: nothing is walked, and the page is not even looked for.
    crate::tally::draw::reset();
    assert!(find_named(&doc, 42, &HashSet::new()).unwrap().is_empty());
    assert_eq!(crate::tally::draw::nodes_walked(), 0);
    assert!(find_named(&doc, 42, &wanted).unwrap_err().message.contains("no page 42"));
}

#[test]
fn named_gives_the_shapes_find_shape_gives_and_refuses_one_that_is_not_there_in_the_words_of_require_shape() {
    let doc = document();
    crate::tally::draw::reset();
    let named = Named::of(&doc, 1, [5, 3, 5, 99]).unwrap();
    assert_eq!(crate::tally::draw::nodes_walked(), 7, "one walk, to the end of the page for the `ID` that is not there");
    for id in [3, 5] {
        assert_eq!(named.require(id).unwrap(), doc.find_shape(Owner::Page(1), id).unwrap());
        assert_eq!(named.get(id), doc.find_shape(Owner::Page(1), id).as_ref());
    }
    // An `ID` that is not on the page is refused in the words of `require_shape`; one that was not asked for is not among the answers either.
    let (ours, theirs) = (named.require(99).unwrap_err(), crate::draw::require_shape(&doc, 1, 99).unwrap_err());
    assert_eq!((ours.message.as_str(), ours.bad_params), (theirs.message.as_str(), theirs.bad_params));
    assert_eq!(ours.message, "page 1 has no shape 99");
    assert!(named.get(99).is_none() && named.get(6).is_none());
    // A page that is not there, refused as `require_shape` refuses it; no `ID`, no walk and no look for the page.
    let (ours, theirs) = (Named::of(&doc, 42, [1]).err().unwrap(), crate::draw::require_shape(&doc, 42, 1).unwrap_err());
    assert_eq!((ours.message, ours.bad_params), (theirs.message, theirs.bad_params));
    crate::tally::draw::reset();
    assert!(Named::of(&doc, 42, []).unwrap().get(1).is_none());
    assert_eq!(crate::tally::draw::nodes_walked(), 0);
}

#[test]
fn the_page_holding_every_id_is_found_with_one_walk_of_each_page() {
    let mut doc = document();
    let mut second = Page::new(2, "Q");
    second.shapes = ShapeList::from_vec(vec![Arc::new(Shape::new(8)), Arc::new(Shape::new(9)), Arc::new(Shape::new(3))]);
    doc.pages.push(Arc::new(second));
    // The first page that holds them all, the page named whatever it holds, and the first page when none does or none are named.
    assert_eq!(page_holding(&doc, None, &[8, 9, 3]), Some(2));
    assert_eq!(page_holding(&doc, None, &[3, 5]), Some(1));
    assert_eq!(page_holding(&doc, None, &[5, 8]), Some(1), "no page holds both: the first page");
    assert_eq!(page_holding(&doc, Some(2), &[5]), Some(2));
    assert_eq!(page_holding(&doc, None, &[]), Some(1));
    assert_eq!(page_holding(&Document::empty(), None, &[1]), None);
    // 4,096 ids on a page of many shapes: found one by one each would be a walk of the page, and here it is the one.
    let mut big = Document::empty();
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec((1..=30_000).map(|id| Arc::new(Shape::new(id))).collect());
    big.pages.push(Arc::new(page));
    let ids: Vec<u32> = (0..4_096).map(|k| 1 + k * 7).collect();
    crate::tally::draw::reset();
    diacraft_doc::work::reset();
    assert_eq!(page_holding(&big, None, &ids), Some(1));
    assert!(crate::tally::draw::nodes_walked() <= 30_000, "one walk of the page");
    assert_eq!(diacraft_doc::work::finds_visited(), 0);
}

#[test]
fn named_lists_each_shape_once_in_document_order_and_refuses_one_that_is_not_there() {
    let doc = document();
    let (_, shapes) = named(&doc, 1, &[6, 5, 6, 1]).unwrap();
    assert_eq!(shapes.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [1, 5, 6]);
    let err = named(&doc, 1, &[1, 42]).unwrap_err();
    assert!(err.bad_params && err.message.contains("no shape 42"), "{err:?}");
}

#[test]
fn outermost_leaves_a_member_named_with_its_group_to_the_group() {
    let doc = document();
    let (_, shapes) = named(&doc, 1, &[2, 3, 4, 5, 6]).unwrap();
    let ids: Vec<u32> = outermost(shapes).iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, [2, 6]);
    // A shape with the id of a member, at the top level, is a different shape and is not inside the group.
    let (_, only) = named(&doc, 1, &[4, 5]).unwrap();
    assert_eq!(outermost(only).iter().map(|(id, _)| *id).collect::<Vec<_>>(), [4]);
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "MAX_SHAPE_DEPTH is the model's nesting depth cap and fits u32")]
fn a_page_deeper_than_the_model_allows_is_walked_to_its_limit_and_not_further() {
    let mut shape = Shape::new(1);
    for id in 2..=(MAX_SHAPE_DEPTH as u32 + 50) {
        let mut outer = Shape::new(id);
        outer.children = ShapeList::from_vec(vec![Arc::new(shape)]);
        shape = outer;
    }
    let mut doc = Document::empty();
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    doc.pages.push(Arc::new(page));
    let scan = scan(&doc, 1, &HashSet::new()).unwrap();
    assert_eq!(scan.count, MAX_SHAPE_DEPTH, "the walk stops at the depth the model allows");
}
