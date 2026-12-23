use super::*;

#[test]
fn a_tangent_falls_back_to_the_next_control_point_and_a_point_has_none() {
    use diacraft_geom::kurbo::{CubicBez, QuadBez};
    let c = PathSeg::Cubic(CubicBez::new(Point::new(0.0, 0.0), Point::new(0.0, 0.0), Point::new(0.0, 1.0), Point::new(1.0, 1.0)));
    let start = tangent(&c, true, 1e-12).unwrap();
    assert!((start.x).abs() < 1e-12 && (start.y - 1.0).abs() < 1e-12, "{start:?}");
    let q = PathSeg::Quad(QuadBez::new(Point::new(2.0, 2.0), Point::new(2.0, 2.0), Point::new(2.0, 2.0)));
    assert_eq!(tangent(&q, true, 1e-12), None);
    assert_eq!(tangent(&q, false, 1e-12), None);
}

#[test]
fn a_path_formula_names_its_section_by_the_number_after_geometry() {
    assert_eq!(path_section("PNTX(POINTALONGPATH(Geometry3.Path,0.5,0,1))"), Some(2));
    assert_eq!(path_section("pntx(pointalongpath(geometry1.path,0.125,0,1))"), Some(0));
    assert_eq!(path_section("POINTALONGPATH(Scratch.A1,0.5)"), Some(u32::MAX), "a call that names no section a reader can find");
    assert_eq!(path_section("POINTALONGPATH(Geometry0.Path,0.5)"), Some(u32::MAX), "there is no section 0 to name");
    assert_eq!(path_section("POINTALONGPATH(Geometry99999999999.Path,0.5)"), Some(u32::MAX), "a number past what a section holds");
    assert_eq!(path_section("Width*0.5"), None);
    assert_eq!(path_section(""), None);
}

#[test]
fn only_a_formula_that_begins_with_guard_is_a_guard() {
    assert!(is_guard("GUARD(Width*0.25)") && is_guard("  guard(1)"));
    assert!(!is_guard("Width*GUARD(1)") && !is_guard("GUAR") && !is_guard("GUARDS(1)") && !is_guard(""));
    assert!(!is_guard("GUARD\u{e9}("), "a multi-byte character where the bracket should be is no guard and no panic");
}

#[test]
fn a_walk_is_charged_a_fifth_over_what_it_reads_and_draws_and_the_arithmetic_saturates() {
    // 6 cells and 15 steps: 6 + 3 * 15 = 51, a fifth over is 62 (rounded up), and 64 for the call.
    assert_eq!(SectionCost { ix: Some(0), cells: 6, steps: 15, curve_work: 0 }.walk(), 126);
    assert_eq!(SectionCost { ix: None, cells: 0, steps: 0, curve_work: 0 }.walk(), 64);
    assert_eq!(SectionCost { ix: None, cells: 0, steps: 0, curve_work: 5_120 }.walk(), 12 + 64, "10 steps for 5,120 multiplications of a spline");
    let huge = SectionCost { ix: None, cells: usize::MAX, steps: usize::MAX, curve_work: u64::MAX }.walk();
    assert!(huge >= u64::MAX / 5, "{huge}");
    assert_eq!([Some("MoveTo"), Some("ArcTo"), Some("Ellipse"), Some("NURBSTo"), Some("Nothing"), None].map(cells_read), [2, 3, 6, 7, 0, 0]);
}

/// An edge of three pieces: the first two the segment 1 (lengths 1 and 1), then a piece of no length, then the segment 2 (length 2).
pub(super) fn three_pieces() -> Edge {
    use diacraft_geom::kurbo::Line;
    let piece = |from: f64, len: f64, segment: u32| Piece {
        seg: PathSeg::Line(Line::new(Point::new(from, 0.0), Point::new(from + len, 0.0))),
        start: from,
        len,
        segment,
    };
    let pieces = vec![piece(0.0, 1.0, 1), piece(1.0, 1.0, 1), piece(2.0, 0.0, 2), piece(2.0, 2.0, 2)];
    Edge {
        number: 0,
        kind: EdgeKind::Curved,
        section_ix: Some(0),
        rows: (1, 2),
        steps: 4,
        length: 4.0,
        pen_row: None,
        step: 0,
        run_area: None,
        pieces,
        bounds: Rect::new(0.0, 0.0, 4.0, 0.0),
        accuracy: 1.0e-9,
    }
}

#[test]
fn a_place_along_an_edge_is_a_segment_and_a_share_of_that_segments_length() {
    let edge = three_pieces();
    let at = |along: f64| edge.segment_place(along).unwrap();
    assert_eq!(at(0.0), (1, 0.0));
    assert_eq!(at(0.5), (1, 0.25), "the segment is both its pieces, 2 long");
    assert_eq!(at(1.0), (1, 0.5), "on the join of two pieces of a segment");
    assert_eq!(at(2.0), (1, 1.0), "on the join of two segments: the end of the earlier");
    assert_eq!(at(3.0), (2, 0.5), "a piece of no length is never chosen");
    assert_eq!(at(4.0), (2, 1.0));
    assert_eq!(at(99.0), (2, 1.0), "past the end is the end");
    assert_eq!(at(f64::NAN), (1, 0.0), "no number is the start");
}
