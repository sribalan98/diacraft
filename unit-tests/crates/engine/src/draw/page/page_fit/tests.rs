use super::*;

#[test]
fn whole_sheets_take_in_what_is_past_the_edge() {
    assert_eq!(sheets_for(0.0, 11.0), 0);
    assert_eq!(sheets_for(-3.0, 11.0), 0);
    assert_eq!(sheets_for(1.0e-7, 11.0), 0, "a box that only touches the edge does not grow the page");
    assert_eq!(sheets_for(0.01, 11.0), 1);
    assert_eq!(sheets_for(11.0, 11.0), 1, "exactly one sheet past the edge is one sheet");
    assert_eq!(sheets_for(11.000_1, 11.0), 2);
    assert_eq!(sheets_for(14.75, 11.0), 2);
    assert_eq!(sheets_for(f64::NAN, 11.0), 0);
    assert_eq!(sheets_for(f64::INFINITY, 11.0), u32::MAX);
    assert_eq!(sheets_for(1.0e300, 11.0), u32::MAX);
}

#[test]
fn an_axis_grows_on_the_sides_a_box_passes_and_stops_at_the_limits() {
    // A Letter landscape page, 11 wide: a box from x 12 to 13.5 needs one sheet on the right.
    assert_eq!(axis(12.0, 13.5, 11.0, (11.0, 1.0), true), (0, 1));
    // From x -1.5 to 5: one on the left.
    assert_eq!(axis(-1.5, 5.0, 11.0, (11.0, 1.0), true), (1, 0));
    // Both sides.
    assert_eq!(axis(-1.0, 12.0, 11.0, (11.0, 1.0), true), (1, 1));
    // The left is not carried on a page too full to shift: only the right grows.
    assert_eq!(axis(-1.0, 12.0, 11.0, (11.0, 1.0), false), (0, 1));
    assert_eq!(axis(-1.0, 5.0, 11.0, (11.0, 1.0), false), (0, 0));
    // Inside: nothing.
    assert_eq!(axis(1.0, 10.0, 11.0, (11.0, 1.0), true), (0, 0));
    // Past the limit on paper (10,000 inches) or in drawing units (1,000,000): left off the page.
    assert_eq!(axis(0.0, 20_000.0, 11.0, (11.0, 1.0), true), (0, 0));
    assert_eq!(axis(0.0, 2_000_000.0, 11.0, (11.0, 100.0), true), (0, 0), "9,000 inches, but more than 1,000,000 drawing units");
    assert_eq!(axis(0.0, f64::INFINITY, 11.0, (11.0, 1.0), true), (0, 0));
}

#[test]
fn the_box_of_the_shapes_holds_their_corners() {
    let doc = Document::new_blank();
    let reader = Reader::new(&doc);
    assert_eq!(bounds(&reader, std::iter::empty()), None);
}

#[test]
fn the_hook_on_a_page_of_a_hundred_thousand_shapes_reads_each_once_for_one_shape_and_is_one_walk_for_several() {
    // Counted, not timed (`integration-tests/crates/engine/it/draw/page/page_setup_cost.rs` holds this to seconds). With Auto Size on, finding where one new shape is asks the index of the page, which with no session's index to ask reads
    // each shape once and then those of the chunk the shape is in; several shapes are found in one walk of the page, a visit to each shape. Neither is a walk for each of the shapes
    // asked about or a search from the top of the page.
    let n = 100_000_u32;
    let mut doc = Document::new_blank();
    if let Some(page) = crate::draw::page_mut(&mut doc, 1) {
        for i in 0..n {
            page.shapes.push(std::sync::Arc::new(diacraft_doc::Shape::new(i + 1)));
        }
    }
    let on = CellEdit::Value(Value::from_text("1"));
    doc.write_cell(&SheetRef::Page(1), &CellAddr::direct("DrawingResizeType"), on, WriteOrigin::Drawing).unwrap();
    crate::tally::draw::reset();
    crate::tally::draw::reset();
    diacraft_doc::work::reset();
    let grew = fit_page(&mut doc, 1, &[n]).unwrap();
    assert!(!grew, "the new shape is inside the page, so it does not grow");
    assert_eq!(crate::tally::draw::nodes_walked(), 0, "no walk of the page for one shape");
    let read = diacraft_doc::work::list_reads();
    assert!(read <= u64::from(n) + 256, "each shape once and those of its chunk again: {read} list elements read for {n} shapes");
    assert_eq!(crate::tally::draw::finds(), 0, "no search from the top of the page for the shape");
    let grew = fit_page(&mut doc, 1, &[1, n]).unwrap();
    assert!(!grew);
    assert_eq!(crate::tally::draw::nodes_walked(), n as usize, "one visit to each shape of the page for two shapes");
    assert_eq!(crate::tally::draw::finds(), 0, "no search from the top of the page for the shapes");
}
