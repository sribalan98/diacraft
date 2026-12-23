use super::*;

/// `n` filled squares of 1 px, each a section of its own, standing apart in a row, and what is made of them.
fn apart(n: u32) -> Option<Vec<Part>> {
    let square = || Section { ix: None, rows: Vec::new(), no_fill: false, no_line: false };
    let sections: Vec<Section> = (0..n).map(|_| square()).collect();
    let walked = (0..n)
        .map(|k| {
            let x = f64::from(k) * 2.0;
            let line = |x, y| Step::Line(Point::new(x, y));
            Some(vec![Step::Move(Point::new(x, 0.0)), line(x + 1.0, 0.0), line(x + 1.0, 1.0), line(x, 1.0), Step::Close])
        })
        .collect();
    let size = Size::new(f64::from(n) * 2.0, 1.0);
    let drawn = Drawn { sections: &sections, walked, size, to_px: Affine::IDENTITY, fill: true, line: true, rounding: 0.0 };
    parts(drawn, &RowBudget::new(0))
}

#[test]
fn outlines_apart_from_one_another_are_paid_for_as_they_are_looked_at_in_pairs() {
    assert_eq!(apart(100).map(|parts| parts.len()), Some(100));
    // 4,100 outlines make 8,402,950 pairs, more than one write may look at.
    assert!(apart(4_100).is_none(), "a shape past the write's budget is written as its box");
}

#[test]
fn an_arc_of_a_very_large_radius_is_built_of_few_curves() {
    let arc = Segment::Arc { rx: 1.0e30, ry: 1.0e30, rotation: 0.0, large: true, sweep: true, x: 1.0e30, y: 0.0 };
    let path = path_of(&[Segment::Move { x: 0.0, y: 0.0 }, arc]);
    assert!(path.elements().len() < 100, "{} elements", path.elements().len());
}

#[test]
fn an_arc_of_radii_too_small_for_its_chord_is_built_of_few_curves() {
    // Radii of 1 and 1e9 cannot span a chord of 2e18: the arc that is drawn has radii of 1e18 and 1e27.
    let arc = Segment::Arc { rx: 1.0, ry: 1.0e9, rotation: 0.0, large: false, sweep: true, x: 2.0e18, y: 0.0 };
    let path = path_of(&[Segment::Move { x: 0.0, y: 0.0 }, arc]);
    assert!(path.elements().len() < 100, "{} elements", path.elements().len());
}
