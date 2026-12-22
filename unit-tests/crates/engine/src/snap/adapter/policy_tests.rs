use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

fn shape(id: u32, pin: (f64, f64), degrees: f64) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .cell("PinX", &pin.0.to_string())
        .cell("PinY", &pin.1.to_string())
        .cell("Width", "2")
        .cell("Height", "1")
        .cell("LocPinX", "1")
        .cell("LocPinY", "0.5")
        .cell("Angle", &degrees.to_radians().to_string())
}

#[test]
fn the_snapping_of_before_the_library_ignores_the_frame_a_caller_tells_and_the_adopted_policy_uses_it() {
    // A shape turned 30 degrees with a guide 0.06 inch past the right of its box and one 0.06 past the top: 0.085 apart together, past a guide's pull. With the frame told, the
    // adopted policy asks once and takes one guide; the policy of before the library (what the harness holds the adapter to) takes each axis apart, as a box square to the page
    // does, whatever the caller says: two guides.
    let mut doc =
        DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20").shape(shape(1, (5.0, 5.0), 30.0))).build();
    let b = crate::snap::bounds_of(&doc, 1, &[1]).unwrap().rect;
    crate::snap::guides::add_guide(&mut doc, 1, Axis::X, b.x1 + 0.06, 0).unwrap();
    crate::snap::guides::add_guide(&mut doc, 1, Axis::Y, b.y1 + 0.06, 0).unwrap();
    let page = SnapPage::read(&doc, 1).unwrap();
    let mut settings = SnapSettings::none();
    settings.snap = true;
    settings.guides = true;
    // The premise is a guide's pull of 8 points (0.0833 inch), which the two guides together, 0.085 apart, are past (the spec's default is 10).
    settings.strength.guides = 8;
    let query = Query { subject: Subject::Box(b), using: Use::Place, moving: &[1], zoom: 96.0, own_points: &[] };
    let ask = |policy: Policy, extras: Extras| snap_in(policy, extras, &doc, &page, &settings, &query);
    let told = Extras { frame: crate::snap::frame_of_shapes(&doc, 1, &[1]), ..Extras::default() };
    assert!(told.frame.is_some());
    assert_eq!(ask(Policy::ADOPTED, told).hits.len(), 1);
    assert_eq!(ask(Policy::ADOPTED, Extras::default()).hits.len(), 2);
    assert_eq!(format!("{:?}", ask(Policy::TODAY, told)), format!("{:?}", ask(Policy::TODAY, Extras::default())));
    assert_eq!(ask(Policy::TODAY, told).hits.len(), 2);
}

/// A page of boxes, each `(id, x0, y0, x1, y1)`, 20 inches square.
fn boxes(list: &[(u32, f64, f64, f64, f64)]) -> Document {
    let mut page = PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20");
    for (id, x0, y0, x1, y1) in list {
        let (w, h) = (x1 - x0, y1 - y0);
        page = page.shape(
            ShapeBuilder::new(*id)
                .cell("PinX", &((x0 + x1) / 2.0).to_string())
                .cell("PinY", &((y0 + y1) / 2.0).to_string())
                .cell("Width", &w.to_string())
                .cell("Height", &h.to_string())
                .cell("LocPinX", &(w / 2.0).to_string())
                .cell("LocPinY", &(h / 2.0).to_string())
                .cell("Angle", "0"),
        );
    }
    DocBuilder::new().page(1, page).build()
}

/// One press of the right arrow on shape 1 (the box (2, 4) to (3, 5)) among `others`: what each policy says, the policy of before the library (an alignment reach of 2 inches
/// across the box, the rest of the page unseen) and the adopted one (the whole page).
fn press_right(others: &[(u32, f64, f64, f64, f64)]) -> (Snapped, Snapped) {
    let mut list = vec![(1, 2.0, 4.0, 3.0, 5.0)];
    list.extend_from_slice(others);
    let doc = boxes(&list);
    let page = SnapPage::read(&doc, 1).unwrap();
    let mut settings = SnapSettings::none();
    settings.snap = true;
    settings.alignment_box = true;
    settings.dynamic_grid = true;
    let query =
        Query { subject: Subject::Box(Rect { x0: 2.0, y0: 4.0, x1: 3.0, y1: 5.0 }), using: Use::Place, moving: &[1], zoom: 96.0, own_points: &[] };
    let extras = Extras { nudge: Some(Nudge { axis: Axis::X, forward: true, tick: 0.125 }), ..Extras::default() };
    let ask = |policy: Policy| snap_in(policy, extras, &doc, &page, &settings, &query);
    (ask(Policy::TODAY), ask(Policy::ADOPTED))
}

#[test]
fn a_key_press_whose_nearest_line_of_a_kind_is_behind_the_box_finds_the_next_line_ahead_and_not_a_farther_stop() {
    // The box (2, 4) to (3, 5); shape 2 (0, 5.5) to (2, 6.5) has its right edge on the box's left edge and its middle behind it; shape 3 (4.5, 5.5)
    // to (6.5, 6.5) is 1.5 inches ahead of the box's right side. For each side the nearest line of its kind is behind or at the side (shape 2's edges
    // at 2 and 0, its middle at 1). A search that read that nearest line and dropped it for not being ahead would never look at shape 3: the key
    // would go on to the page's right margin, 16.75 inches on, a stop that is not limited by the reach (with nothing ahead at all it would move the
    // tick). The library asks for the nearest line strictly past the side, so with a reach of 2 inches the press stops at shape 3's left edge, 1.5
    // inches on (the box's right side onto it: any side meets any line under that policy). The adopted policy, which sees the whole page and has no
    // reach, always finds shape 3, and lines a side up with the same side of it: the left side, 2.5 inches on.
    let (today, adopted) = press_right(&[(2, 0.0, 5.5, 2.0, 6.5), (3, 4.5, 5.5, 6.5, 6.5)]);
    assert_eq!((today.dx, today.dy, today.hits.len()), (1.5, 0.0, 1), "{today:?}");
    let h = today.hits[0];
    assert_eq!((h.target, h.axis, h.line, h.anchor, h.shape), (Target::Alignment, Some(Axis::X), 4.5, Anchor::High, Some(3)), "{h:?}");
    assert_eq!((adopted.dx, adopted.dy, adopted.hits.len()), (2.5, 0.0, 1), "{adopted:?}");
    let h = adopted.hits[0];
    assert_eq!((h.target, h.axis, h.line, h.anchor, h.shape), (Target::Alignment, Some(Axis::X), 4.5, Anchor::Low, Some(3)), "{h:?}");
    // Past the reach (shape 3 at 7.5, 4.5 inches ahead of the side and beyond the 2 inches round the box), the policy with a reach does not see it and the press goes to the margin; the
    // adopted policy, which sees the whole page, goes to it (its left side onto the left edge, 5.5 inches).
    let (today, adopted) = press_right(&[(2, 0.0, 5.5, 2.0, 6.5), (3, 7.5, 5.5, 9.5, 6.5)]);
    assert_eq!((today.dx, today.hits.len(), today.hits[0].target), (16.75, 1, Target::PageMargin), "{today:?}");
    assert_eq!((adopted.dx, adopted.hits.len()), (5.5, 1), "{adopted:?}");
}
