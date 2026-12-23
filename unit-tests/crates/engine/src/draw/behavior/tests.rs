use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList};

use super::super::page_mut;
use super::*;

/// A page of `n` bare shapes with the `ID`s 1 to `n`.
fn page_of(n: u32) -> Document {
    let mut doc = Document::new_blank();
    page_mut(&mut doc, 1).unwrap().shapes = ShapeList::from_vec((1..=n).map(|id| Arc::new(Shape::new(id))).collect());
    doc
}

/// The work of a call is the walks of the page it makes: **one**, for however many shapes it names, and no search for each (a search for each of 4,096 shapes of a page of 30,000 is
/// 60 million visits), whether it reads the shapes or writes them.
#[test]
fn a_call_is_one_walk_of_the_page_whatever_the_number_of_shapes_it_names() {
    let mut doc = page_of(30_000);
    let ids: Vec<u32> = (0..4_096).map(|k| 1 + k * 7).collect();
    crate::tally::draw::reset();
    diacraft_doc::work::reset();
    let change = BehaviorChange { route_through_x: Some(true), plow: Some(Plow::Always), ..BehaviorChange::default() };
    assert_eq!(set_behavior(&mut doc, 1, &ids, &change).unwrap(), 4_096);
    assert!(crate::tally::draw::nodes_walked() <= 30_000, "one walk of the page to write the shapes");
    assert_eq!(diacraft_doc::work::finds_visited(), 0, "no search for a shape by its ID");
    crate::tally::draw::reset();
    let read = shape_behavior(&doc, 1, &ids).unwrap();
    assert_eq!(read.len(), 4_096);
    assert!(read.iter().all(|b| b.route_through_x && b.plow == Plow::Always && b.why_not.is_some()));
    assert!(crate::tally::draw::nodes_walked() <= 30_000, "one walk of the page to read them");
    assert_eq!(diacraft_doc::work::finds_visited(), 0);
    // The same call again writes nothing.
    assert_eq!(set_behavior(&mut doc, 1, &ids, &change).unwrap(), 0);
}

/// The answer is in the order the shapes were named, each once, and not the page's.
#[test]
fn the_query_answers_in_the_order_asked_and_names_each_shape_once() {
    let doc = page_of(10);
    let read = shape_behavior(&doc, 1, &[7, 3, 7, 9, 3]).unwrap();
    assert_eq!(read.iter().map(|b| b.id).collect::<Vec<_>>(), [7, 3, 9]);
    assert_eq!(shape_behavior(&doc, 1, &[3, 99]).unwrap_err().message, "page 1 has no shape 99");
    assert_eq!(shape_behavior(&doc, 4, &[3]).unwrap_err().message, "there is no page 4");
}

#[test]
fn the_words_of_each_list_are_read_in_any_case_and_a_choice_is_read_back_from_its_flags() {
    for placement in Placement::ALL {
        assert_eq!(Placement::from_word(placement.word()), Some(placement));
        assert_eq!(Placement::of_flags(placement.flags()), placement);
    }
    assert_eq!(Placement::from_word(" Route-Around "), Some(Placement::RouteAround));
    assert_eq!(Placement::from_word("front"), None);
    for plow in Plow::ALL {
        assert_eq!(Plow::from_word(plow.word()), Some(plow));
        assert_eq!(Plow::from_code(f64::from(plow.code())), plow);
    }
    assert_eq!(Plow::from_word("AS PAGE"), Some(Plow::AsPage));
    assert_eq!(Plow::from_code(7.0), Plow::AsPage, "a number no choice has reads as the page's");
    assert_eq!(Plow::from_code(f64::NAN), Plow::AsPage);
}

#[test]
fn a_placement_replaces_the_flags_1_2_and_4_and_keeps_every_other() {
    for held in 0..=255u8 {
        for placement in Placement::ALL {
            let next = with_placement(held, placement);
            assert_eq!(next & 7, placement.flags(), "{held} {placement:?}: exactly the flags of the choice");
            assert_eq!(next & !7, held & !7, "{held} {placement:?}: the rest is kept");
            assert_eq!(Placement::of_flags(next), placement, "{held} {placement:?}: read back as the choice");
        }
        for flag in [1u8, 2, 4, 32, 128] {
            assert_eq!(with_flag(held, flag, true) & flag, flag);
            assert_eq!(with_flag(held, flag, false) & flag, 0);
            assert_eq!(with_flag(held, flag, true) & !flag, held & !flag, "the others are kept");
            assert_eq!(with_flag(held, flag, false) & !flag, held & !flag);
        }
    }
}
