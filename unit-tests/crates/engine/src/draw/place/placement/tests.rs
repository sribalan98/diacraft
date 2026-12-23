use std::sync::Arc;

use diacraft_doc::{Cell, Connect, Connects, Shape, ShapeList, Value};

use super::*;

#[test]
fn a_place_is_read_from_its_name_in_any_case_and_with_either_hyphen_and_the_nine_are_named_once() {
    for place in Place::ALL {
        assert_eq!(Place::parse(place.name()), Some(place));
        assert_eq!(Place::parse(&place.name().to_uppercase()), Some(place));
        assert_eq!(Place::parse(&place.name().replace('-', "_")), Some(place));
        assert_eq!(Place::parse(&place.name().replace('-', " ")), Some(place));
    }
    assert_eq!(Place::parse("centre"), Some(Place::Center));
    assert_eq!(Place::parse("Top-Centre"), Some(Place::TopCenter));
    assert_eq!(Place::parse("middle-center"), Some(Place::Center));
    for no in ["", "top", "left", "top-left-ish", "centre-centre", &"x".repeat(1_000)] {
        assert_eq!(Place::parse(no), None, "{no:?}");
    }
    let names: HashSet<&str> = Place::ALL.iter().map(|p| p.name()).collect();
    assert_eq!(names.len(), 9);
}

#[test]
fn the_nine_places_are_the_corners_the_middles_of_the_sides_and_the_middle_of_a_box_with_the_top_at_the_height() {
    let (w, h) = (4.0, 2.0);
    let at = |p: Place| {
        let (fx, fy) = p.fractions();
        (w * fx, h * fy)
    };
    assert_eq!(at(Place::TopLeft), (0.0, 2.0));
    assert_eq!(at(Place::BottomRight), (4.0, 0.0));
    assert_eq!(at(Place::Center), (2.0, 1.0));
    assert_eq!(at(Place::MiddleRight), (4.0, 1.0));
    assert_eq!(at(Place::BottomCenter), (2.0, 0.0));
    for p in Place::ALL {
        assert_eq!(place_of(at(p), w, h), Some(p));
    }
    assert_eq!(place_of((1.0, 1.0), w, h), None);
}

#[test]
fn an_angle_is_shown_from_0_up_to_360_and_a_turn_back_to_zero_is_zero() {
    assert_eq!(degrees_to_360(0.0), 0.0);
    assert_eq!(degrees_to_360(-0.0), 0.0);
    assert_eq!(degrees_to_360(std::f64::consts::FRAC_PI_2), 90.0);
    assert_eq!(degrees_to_360(-std::f64::consts::FRAC_PI_2), 270.0);
    assert_eq!(degrees_to_360(std::f64::consts::PI), 180.0);
    assert_eq!(degrees_to_360(std::f64::consts::TAU), 0.0);
    assert_eq!(degrees_to_360(-1.0e-12), 0.0, "a hair under a turn is no turn");
    // A file holds thirty degrees to thirteen places of radians.
    let thirty_in_a_file = (30.0_f64.to_radians() * 1.0e13).round() / 1.0e13;
    assert_eq!(degrees_to_360(thirty_in_a_file), 30.0, "thirteen places of radians are thirty degrees");
    assert_eq!(degrees_to_360(f64::NAN), 0.0);
    assert_eq!(degrees_to_360(f64::INFINITY), 0.0);
    for radians in [-3.0, -0.001, 0.001, 3.0, 6.2] {
        let d = degrees_to_360(radians);
        assert!((0.0..360.0).contains(&d), "{radians} -> {d}");
    }
}

/// A page of `n` rectangles with the `ID`s 1 to `n`, none glued to anything, on a blank document.
fn page_of(n: u32) -> Document {
    let mut doc = Document::new_blank();
    if let Some(page) = crate::draw::page_mut(&mut doc, 1) {
        let mut shapes = Vec::with_capacity(n as usize);
        for id in 1..=n {
            let mut sheet = diacraft_doc::Sheet::default();
            for (name, value) in [("PinX", "5"), ("PinY", "5"), ("Width", "2"), ("Height", "1")] {
                sheet.cells.insert(diacraft_doc::CellName::new(name), Cell::constant(Value::from_text(value)).with_unit("IN"));
            }
            sheet.cells.insert(diacraft_doc::CellName::new("LocPinX"), Cell::with_formula("Width*0.5", Some(Value::from_text("1"))).with_unit("IN"));
            sheet
                .cells
                .insert(diacraft_doc::CellName::new("LocPinY"), Cell::with_formula("Height*0.5", Some(Value::from_text("0.5"))).with_unit("IN"));
            let mut shape = Shape::new(id);
            shape.sheet = Arc::new(sheet);
            shapes.push(Arc::new(shape));
        }
        page.shapes = ShapeList::from_vec(shapes);
    }
    doc
}

#[test]
fn the_pin_of_four_thousand_ninety_six_shapes_on_a_page_of_twenty_thousand_is_found_with_one_walk_and_no_search_for_a_shape() {
    // Counted, not timed: the shapes are found by one walk of the page (a visit to each shape of it), and no shape is looked for from the top of
    // the page by its `ID` (`Reader::find`), whatever the number named.
    let n = 20_000_u32;
    let mut doc = page_of(n);
    let ids: Vec<u32> = (1..=4_096).collect();
    crate::tally::draw::reset();
    crate::tally::draw::reset();
    let pinned = pin_shapes(&mut doc, 1, &ids, PinAt::Place(Place::TopLeft)).unwrap();
    assert_eq!(pinned, 4_096);
    assert_eq!(crate::tally::draw::nodes_walked(), n as usize, "one visit to each shape of the page");
    assert_eq!(crate::tally::draw::finds(), 0, "no search from the top of the page for a shape");
    // And the same pin again is nothing to write: the document is as it was.
    let again = doc.clone();
    assert_eq!(pin_shapes(&mut doc, 1, &ids, PinAt::Place(Place::TopLeft)).unwrap(), 0);
    assert_eq!(doc, again);
}

#[test]
fn the_size_of_four_thousand_ninety_six_shapes_on_a_page_of_twenty_thousand_is_one_walk_and_hands_the_routing_no_shape_that_has_no_connector() {
    let n = 20_000_u32;
    let mut doc = page_of(n);
    let ids: Vec<u32> = (1..=4_096).collect();
    crate::tally::draw::reset();
    crate::tally::draw::reset();
    let sized = size_shapes(&mut doc, 1, &ids, Some(3.0), None).unwrap();
    assert_eq!(sized.sized, 4_096);
    assert_eq!(crate::tally::draw::nodes_walked(), n as usize, "one visit to each shape of the page");
    assert_eq!(crate::tally::draw::finds(), 0, "no shape of the 4,096 is looked up from the top of the page: none has a connector");
}

#[test]
fn the_routing_is_handed_the_shapes_a_connector_is_glued_to_and_no_others() {
    // 3 rectangles; a connector row glues connector 4 (not on the page: a row alone) to shape 2.
    let mut doc = page_of(3);
    if let Some(page) = crate::draw::page_mut(&mut doc, 1) {
        page.connects = Connects::from_vec(vec![Connect { from_sheet: 4, from_cell: Some(Arc::from("BeginX")), to_sheet: 2, ..Connect::default() }]);
    }
    assert_eq!(glued_to(&doc, 1), HashSet::from([2]));
    assert!(glued_to(&doc, 9).is_empty(), "a page that is not there");
}

#[test]
fn the_placements_of_four_thousand_ninety_six_shapes_are_one_walk() {
    let n = 20_000_u32;
    let doc = page_of(n);
    let ids: Vec<u32> = (1..=4_096).collect();
    crate::tally::draw::reset();
    crate::tally::draw::reset();
    let all = placements(&doc, 1, &ids).unwrap();
    assert_eq!(all.len(), 4_096);
    assert_eq!(crate::tally::draw::nodes_walked(), n as usize);
    assert_eq!(crate::tally::draw::finds(), 0);
    assert!(all.iter().all(|p| p.place == Some(Place::Center) && p.pin == (5.0, 5.0) && p.angle == 0.0));
    let err = placements(&doc, 1, &[1, n + 1]).unwrap_err();
    assert!(err.bad_params && err.message.contains("no shape"), "{err:?}");
}
