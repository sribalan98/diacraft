use diacraft_container::xml::parse;
use kurbo::{PathEl, PathSeg, Shape as _};

use super::*;

const FRAME: Frame = Frame { width: 400.0, height: 300.0, font_size: 16.0 };

fn shape(xml: &str) -> Result<Option<Outline>, ReadError> {
    let el = parse(xml.as_bytes()).unwrap();
    let name = el.local().to_owned();
    outline(&el, &name, FRAME, 0.01, &mut Segments::new(10_000))
}

fn bounds(xml: &str) -> Rect {
    shape(xml).unwrap().unwrap().path.bounding_box()
}

#[track_caller]
fn assert_box(got: Rect, want: [f64; 4]) {
    for (g, w) in [got.x0, got.y0, got.x1, got.y1].into_iter().zip(want) {
        assert!((g - w).abs() < 0.02, "{got:?}, wanted {want:?}");
    }
}

#[test]
fn the_basic_shapes_have_their_boxes() {
    assert_box(bounds("<rect x=\"10\" y=\"20\" width=\"30\" height=\"40\"/>"), [10.0, 20.0, 40.0, 60.0]);
    assert_box(bounds("<rect width=\"50%\" height=\"10%\"/>"), [0.0, 0.0, 200.0, 30.0]);
    assert_box(bounds("<circle cx=\"50\" cy=\"60\" r=\"10\"/>"), [40.0, 50.0, 60.0, 70.0]);
    assert_box(bounds("<ellipse cx=\"0\" cy=\"0\" rx=\"20\" ry=\"auto\"/>"), [-20.0, -20.0, 20.0, 20.0]);
    assert_box(bounds("<line x1=\"1\" y1=\"2\" x2=\"3\" y2=\"4\"/>"), [1.0, 2.0, 3.0, 4.0]);
    assert_box(bounds("<polygon points=\"0,0 10,0 5,8\"/>"), [0.0, 0.0, 10.0, 8.0]);
}

#[test]
fn a_rectangle_rounds_its_corners_by_the_radius_given_or_its_twin_held_to_half_the_side() {
    let path = shape("<rect width=\"100\" height=\"40\" rx=\"10\"/>").unwrap().unwrap().path;
    assert_eq!(path.segments().filter(|s| matches!(s, PathSeg::Cubic(_))).count(), 4);
    assert_box(path.bounding_box(), [0.0, 0.0, 100.0, 40.0]);
    // rx 80 of a side 100 is 50, and ry takes rx, held to half the height.
    let path = shape("<rect width=\"100\" height=\"40\" rx=\"80\"/>").unwrap().unwrap().path;
    assert_eq!(path.elements().first(), Some(&PathEl::MoveTo(Point::new(50.0, 0.0))));
}

#[test]
fn what_draws_nothing_is_nothing_and_what_is_negative_or_broken_is_refused() {
    for nothing in [
        "<rect width=\"0\" height=\"4\"/>",
        "<circle r=\"0\"/>",
        "<ellipse rx=\"3\" ry=\"0\"/>",
        "<polyline points=\"1 2\"/>",
        "<path/>",
        "<path d=\"\"/>",
        "<path d=\"M 1 1\"/>",
    ] {
        assert!(shape(nothing).unwrap().is_none(), "{nothing}");
    }
    for bad in [
        "<rect width=\"-1\" height=\"4\"/>",
        "<circle r=\"-1\"/>",
        "<rect width=\"x\" height=\"4\"/>",
        "<polygon points=\"1 2 3\"/>",
        "<polygon points=\"1 2 three 4\"/>",
        "<path d=\"M 0 0 L 1\"/>",
        "<path d=\"L 0 0\"/>",
        "<path d=\"M 0 0 L 1e12 0\"/>",
        "<path d=\"M 0 0 L 1e999 0\"/>",
    ] {
        assert!(matches!(shape(bad), Err(ReadError::Malformed { .. })), "{bad}");
    }
}

#[test]
fn path_commands_are_read_with_their_relative_and_smooth_forms() {
    let path = shape("<path d=\"m10 10 h20 v20 h-20 z m40 0 q10 -20 20 0 t20 0 c0 10 10 10 10 0 s10 -10 10 0\"/>").unwrap().unwrap().path;
    let moves = path.elements().iter().filter(|e| matches!(e, PathEl::MoveTo(_))).count();
    assert_eq!(moves, 2);
    // The relative move after Z starts from where the subpath began.
    assert!(path.elements().contains(&PathEl::MoveTo(Point::new(50.0, 10.0))));
    // T reflects the control point of the Q before it, S the second control point of the C before it.
    assert!(path.elements().contains(&PathEl::QuadTo(Point::new(80.0, 30.0), Point::new(90.0, 10.0))));
    assert!(path.elements().contains(&PathEl::CurveTo(Point::new(100.0, 0.0), Point::new(110.0, 0.0), Point::new(110.0, 10.0))));
}

#[test]
fn a_command_after_a_close_starts_a_subpath_where_the_closed_one_began() {
    let path = shape("<path d=\"M5 5 L10 5 Z L5 10\"/>").unwrap().unwrap().path;
    assert_eq!(
        path.elements(),
        [
            PathEl::MoveTo(Point::new(5.0, 5.0)),
            PathEl::LineTo(Point::new(10.0, 5.0)),
            PathEl::ClosePath,
            PathEl::MoveTo(Point::new(5.0, 5.0)),
            PathEl::LineTo(Point::new(5.0, 10.0))
        ]
    );
}

#[test]
fn an_arc_has_the_bounds_of_the_ellipse_it_is_a_piece_of() {
    // A half circle of radius 50 from (0,0) to (100,0), swept clockwise on the screen: it rises to y = -50.
    assert_box(bounds("<path d=\"M0 0 A50 50 0 0 1 100 0\"/>"), [0.0, -50.0, 100.0, 0.0]);
    assert_box(bounds("<path d=\"M0 0 A50 50 0 0 0 100 0\"/>"), [0.0, 0.0, 100.0, 50.0]);
    // A large arc of three quarters.
    assert_box(bounds("<path d=\"M50 0 A50 50 0 1 1 0 50\"/>"), [0.0, 0.0, 100.0, 100.0]);
    // Radii too small to reach are made larger.
    assert_box(bounds("<path d=\"M0 0 A1 1 0 0 1 100 0\"/>"), [0.0, -50.0, 100.0, 0.0]);
    // A turned ellipse: 80 by 20 turned a quarter is 20 across and 80 up and down.
    let b = bounds("<path d=\"M0 0 A40 10 90 1 1 0 0.001\"/>");
    assert!((b.height() - 80.0).abs() < 0.1 && (b.width() - 20.0).abs() < 0.1, "{b:?}");
    // A radius of 0 is a line.
    let path = shape("<path d=\"M0 0 A0 50 0 0 1 100 0\"/>").unwrap().unwrap().path;
    assert_eq!(path.elements().len(), 2);
}
