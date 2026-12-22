use kurbo::{Cap, Shape as _};

use super::*;

/// The path of these elements.
fn path(elements: &[PathEl]) -> BezPath {
    BezPath::from_vec(elements.to_vec())
}

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

#[test]
fn a_path_with_no_subpath_that_goes_nowhere_is_borrowed() {
    let lines = path(&[PathEl::MoveTo(p(0.0, 0.0)), PathEl::LineTo(p(1.0, 0.0)), PathEl::LineTo(p(1.0, 0.0)), PathEl::ClosePath]);
    assert!(matches!(without_points(&lines), Cow::Borrowed(_)));
    // A move with nothing after it draws nothing in either stroker and stays.
    let moves = path(&[PathEl::MoveTo(p(0.0, 0.0)), PathEl::MoveTo(p(2.0, 2.0))]);
    assert!(matches!(without_points(&moves), Cow::Borrowed(_)));
    assert!(matches!(without_points(&BezPath::new()), Cow::Borrowed(_)));
}

#[test]
fn a_subpath_that_goes_nowhere_is_taken_out_whatever_its_segments() {
    let (a, b) = (p(5.0, 5.0), p(6.0, 6.0));
    for nowhere in [
        &[PathEl::MoveTo(a), PathEl::LineTo(a)][..],
        &[PathEl::MoveTo(a), PathEl::LineTo(a), PathEl::LineTo(a)],
        &[PathEl::MoveTo(a), PathEl::QuadTo(a, a)],
        &[PathEl::MoveTo(a), PathEl::CurveTo(a, a, a)],
        &[PathEl::MoveTo(a), PathEl::ClosePath],
        &[PathEl::MoveTo(a), PathEl::LineTo(a), PathEl::ClosePath],
    ] {
        let real = [PathEl::MoveTo(p(0.0, 0.0)), PathEl::LineTo(b)];
        let whole = path(&[&real[..], nowhere, &real[..]].concat());
        assert_eq!(without_points(&whole).elements(), [real, real].concat(), "{nowhere:?}");
    }
}

#[test]
fn a_subpath_with_one_segment_of_length_is_kept_whole() {
    let a = p(5.0, 5.0);
    for kept in [
        &[PathEl::MoveTo(a), PathEl::LineTo(a), PathEl::LineTo(p(6.0, 5.0))][..],
        &[PathEl::MoveTo(a), PathEl::QuadTo(p(6.0, 5.0), a)],
        &[PathEl::MoveTo(a), PathEl::CurveTo(a, p(6.0, 5.0), a)],
        &[PathEl::MoveTo(a), PathEl::LineTo(p(6.0, 5.0)), PathEl::LineTo(a), PathEl::ClosePath],
    ] {
        assert_eq!(without_points(&path(kept)).elements(), kept);
    }
}

#[test]
fn what_goes_on_after_a_close_keeps_its_start_when_the_part_before_it_is_taken_out() {
    let (a, b) = (p(1.0, 1.0), p(3.0, 1.0));
    // The closed part goes nowhere; the line after it starts where the closed subpath started.
    let whole = path(&[PathEl::MoveTo(a), PathEl::ClosePath, PathEl::LineTo(b)]);
    assert_eq!(without_points(&whole).elements(), [PathEl::MoveTo(a), PathEl::LineTo(b)]);
    // A part after a close that goes nowhere is taken out, and the closed part before it stays.
    let whole = path(&[PathEl::MoveTo(a), PathEl::LineTo(b), PathEl::ClosePath, PathEl::LineTo(a)]);
    assert_eq!(without_points(&whole).elements(), [PathEl::MoveTo(a), PathEl::LineTo(b), PathEl::ClosePath]);
}

#[test]
fn a_dashed_pen_lays_its_dashes_out_and_drops_those_of_no_length() {
    let line = kurbo::Line::new(p(0.0, 0.0), p(6.0, 0.0)).to_path(0.1);
    let solid = Stroke::new(1.0).with_caps(Cap::Round);
    let (path, pen) = for_stroker(&line, &solid);
    assert!(matches!(path, Cow::Borrowed(_)) && matches!(pen, Cow::Borrowed(_)));
    let dashed = solid.clone().with_dashes(0.0, [2.0, 1.0]);
    let (path, pen) = for_stroker(&line, &dashed);
    assert!(pen.dash_pattern.is_empty());
    assert_eq!(path.elements(), kurbo::dash(line.iter(), 0.0, &[2.0, 1.0]).collect::<BezPath>().elements());
    // Marks of no length: the stroker would paint a dot of each.
    let dots = solid.with_dashes(0.0, [0.0, 1.5]);
    assert!(for_stroker(&line, &dots).0.segments().next().is_none());
}
