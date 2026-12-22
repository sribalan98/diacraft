use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, TAU};

use diacraft_doc::{Document, Owner, RowKey, ShapeRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use kurbo::{Affine, Point, Vec2};

use super::round::Round;
use super::segment::{GoesOn, Segment, segments};
use super::*;
use crate::draw::Reader;
use crate::snap::geometry::Budget;

fn close(a: Point, b: (f64, f64)) -> bool {
    (a - Point::new(b.0, b.1)).hypot() < 1.0e-6
}

/// A shape with its lower left corner at (`x`, `y`), `w` by `h`, whose one `Geometry` section has the rows `rows`: a type, and its cells in the order X, Y, A, B, C, D.
fn shape(id: u32, (x, y, w, h): (f64, f64, f64, f64), rows: &[(&str, &[f64])]) -> ShapeBuilder {
    let cells = [("PinX", x), ("PinY", y), ("Width", w), ("Height", h), ("LocPinX", 0.0), ("LocPinY", 0.0)];
    let mut shape = cells.iter().fold(ShapeBuilder::new(id), |s, (name, v)| s.cell(name, &v.to_string()));
    for (i, (kind, values)) in rows.iter().enumerate() {
        let key = RowKey::Ix(u32::try_from(i + 1).unwrap());
        shape = shape.row_type("Geometry", Some(0), key.clone(), kind);
        for (name, v) in ["X", "Y", "A", "B", "C", "D"].iter().zip(*values) {
            shape = shape.row_cell("Geometry", Some(0), key.clone(), name, &v.to_string());
        }
    }
    shape
}

fn page(shape: ShapeBuilder) -> Document {
    DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20").shape(shape)).build()
}

/// The segments of the one shape of a page, in paper inches.
fn read(shape: ShapeBuilder) -> Vec<Segment> {
    let doc = page(shape);
    let (found, cut) = segments(&Reader::new(&doc), &ShapeRef { owner: Owner::Page(1), path: vec![0] }, 1.0, &mut Budget::new());
    assert!(!cut);
    found
}

#[test]
fn the_place_of_an_ellipse_nearest_to_a_point_is_where_the_line_to_it_is_square_to_the_ellipse() {
    let round = Round { centre: Point::new(3.0, -2.0), u: Vec2::new(2.0, 1.0), v: Vec2::new(-0.5, 1.0) };
    for i in 0..48 {
        let (out, t) = (0.2 + f64::from(i) * 0.1, f64::from(i) * 0.7);
        let p = round.centre + Vec2::new(t.cos(), t.sin()) * out;
        let near = round.nearest(p);
        assert!((0.0..TAU).contains(&near));
        let (at, way) = (round.at(near), round.heading(near));
        assert!(((at - p).dot(way) / way.hypot()).abs() < 1.0e-6, "{i}: square to it");
        let least = (0..2_000).map(|k| (round.at(f64::from(k) * TAU / 2_000.0) - p).hypot()).fold(f64::INFINITY, f64::min);
        assert!((at - p).hypot() <= least + 1.0e-9, "{i}: no place tried is nearer");
    }
    let circle = Round::circle(Point::new(1.0, 1.0), 2.0);
    assert!(close(circle.at(circle.nearest(Point::new(9.0, 1.0))), (3.0, 1.0)));
}

#[test]
fn a_line_crosses_an_ellipse_twice_touches_it_or_misses_it() {
    let circle = Round::circle(Point::new(5.0, 5.0), 2.0);
    let on = |offset: f64| -> Vec<Point> { circle.crossed_by(Vec2::new(1.0, 0.0), offset).into_iter().map(|t| circle.at(t)).collect() };
    let mut two = on(5.0);
    two.sort_by(|a, b| a.y.total_cmp(&b.y));
    assert!(two.len() == 2 && close(two[0], (5.0, 3.0)) && close(two[1], (5.0, 7.0)), "{two:?}");
    assert!(on(7.0).iter().all(|p| close(*p, (7.0, 5.0))) && !on(7.0).is_empty());
    assert!(on(7.1).is_empty() && on(f64::NAN).is_empty());
    assert!(circle.crossed_by(Vec2::ZERO, 1.0).is_empty(), "a line with no direction");
}

#[test]
fn an_ellipse_that_is_flattened_or_not_a_number_is_none() {
    let circle = Round::circle(Point::new(1.0, 0.0), 1.0);
    let turned = circle.carried(Affine::rotate(FRAC_PI_2) * Affine::scale_non_uniform(2.0, 1.0)).unwrap();
    assert!(close(turned.centre, (0.0, 2.0)) && (turned.u.hypot() - 2.0).abs() < 1.0e-12 && (turned.v.hypot() - 1.0).abs() < 1.0e-12);
    assert_eq!(circle.carried(Affine::scale_non_uniform(1.0, 0.0)), None);
    assert_eq!(circle.carried(Affine::scale(f64::INFINITY)), None);
    assert_eq!(Round::circle(Point::ORIGIN, 0.0).carried(Affine::IDENTITY), None);
}

/// Each side of a polygon is a segment with its ends, its middle and the way it leaves each end.
#[test]
fn a_polygon_gives_its_sides_as_segments() {
    let sides =
        read(shape(1, (2.0, 3.0, 4.0, 2.0), &[("MoveTo", &[0.0, 0.0]), ("LineTo", &[4.0, 0.0]), ("LineTo", &[4.0, 2.0]), ("LineTo", &[0.0, 0.0])]));
    assert_eq!(sides.len(), 3);
    let [start, last] = sides[0].ends().unwrap();
    assert!(close(start.at, (2.0, 3.0)) && close(last.at, (6.0, 3.0)));
    assert_eq!((start.out, last.out), (Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0)), "out of the segment at each end");
    assert!(close(sides[0].middle().unwrap().at, (4.0, 3.0)) && sides[0].is_straight() && sides[0].goes_on(true).is_none());
    let near = sides[1].nearest(Point::new(6.1, 4.0), 0.2, &mut 0, 10).unwrap();
    assert!(close(near.at, (6.0, 4.0)) && (near.distance - 0.1).abs() < 1.0e-9);
    assert!(sides[1].nearest(Point::new(6.1, 4.0), 0.05, &mut 0, 10).is_none(), "farther than it is looked for");
    assert!(sides[1].nearest(Point::new(6.1, 4.0), 0.2, &mut 10, 10).is_none(), "and none past the most that are weighed");
}

/// An arc is one segment whatever it is drawn with, and keeps the circle it is part of: here a quarter of the circle of radius 2 about (2, 3).
#[test]
fn an_arc_is_one_segment_of_its_ellipse() {
    let bow = 2.0 * (1.0 - FRAC_1_SQRT_2);
    let arcs = read(shape(1, (2.0, 3.0, 2.0, 2.0), &[("MoveTo", &[2.0, 0.0]), ("ArcTo", &[0.0, 2.0, bow])]));
    assert_eq!(arcs.len(), 1);
    let round = arcs[0].round().expect("an arc of a circle");
    assert!(close(round.centre, (2.0, 3.0)) && (round.u.hypot() - 2.0).abs() < 1.0e-9, "{round:?}");
    assert!(close(arcs[0].middle().unwrap().at, (2.0 + 2.0 * FRAC_1_SQRT_2, 3.0 + 2.0 * FRAC_1_SQRT_2)));
    let [start, last] = arcs[0].ends().unwrap();
    assert!((start.out - Vec2::new(0.0, -1.0)).hypot() < 1.0e-4 && (last.out - Vec2::new(-1.0, 0.0)).hypot() < 1.0e-4, "{start:?} {last:?}");
    assert_eq!(arcs[0].goes_on(true), Some(GoesOn::Round(round)));
    // An elliptical arc through its own middle is the same.
    let mid = 2.0 * FRAC_1_SQRT_2;
    let same = read(shape(1, (2.0, 3.0, 2.0, 2.0), &[("MoveTo", &[2.0, 0.0]), ("EllipticalArcTo", &[0.0, 2.0, mid, mid, 0.0, 1.0])]));
    assert!(close(same[0].round().unwrap().centre, (2.0, 3.0)));
}

/// A whole ellipse has a centre and tangents, and no end and no middle.
#[test]
fn a_whole_ellipse_has_no_ends() {
    let whole = read(shape(1, (2.0, 3.0, 4.0, 2.0), &[("Ellipse", &[2.0, 1.0, 4.0, 1.0, 2.0, 2.0])]));
    assert_eq!(whole.len(), 1);
    assert!(close(whole[0].round().unwrap().centre, (4.0, 4.0)));
    assert!(whole[0].ends().is_none() && whole[0].middle().is_none() && !whole[0].is_straight());
}

/// A curve that is no arc goes on along the circle that fits its end: the same direction, the same bend. One that is straight there goes on straight.
#[test]
fn a_free_curve_goes_on_along_the_circle_that_fits_its_end() {
    let curve = read(shape(1, (1.0, 1.0, 4.0, 4.0), &[("MoveTo", &[0.0, 0.0]), ("RelCubBezTo", &[1.0, 1.0, 0.5, 0.0, 1.0, 0.5])]));
    assert_eq!(curve.len(), 1);
    let [_, last] = curve[0].ends().unwrap();
    let Some(GoesOn::Round(circle)) = curve[0].goes_on(true) else { panic!("bent at its end") };
    let t = circle.nearest(last.at);
    assert!((circle.at(t) - last.at).hypot() < 1.0e-6, "through the end");
    let way = circle.heading(t);
    assert!((way / way.hypot()).cross(last.out).abs() < 1.0e-6, "the same direction");
    // At its end the first derivative of the cubic is (0, 6) and the second (-12, 0): the radius is 6 cubed over 6 times 12.
    let radius = 3.0;
    assert!((circle.u.hypot() - radius).abs() < 1.0e-6, "{} and {radius}", circle.u.hypot());
    let straight = read(shape(1, (1.0, 1.0, 4.0, 4.0), &[("MoveTo", &[0.0, 0.0]), ("RelCubBezTo", &[1.0, 1.0, 0.25, 0.25, 0.75, 0.75])]));
    assert_eq!(straight[0].goes_on(true), Some(GoesOn::Straight));
}

/// A curve of a file may run to any number: one past the limit of a coordinate is no segment, and the middle of one just within it is found, in a search that ends.
#[test]
fn a_curve_past_the_limit_of_a_coordinate_is_no_segment_and_one_within_it_has_its_middle() {
    let curve = |size: f64| read(shape(1, (0.0, 0.0, size, size), &[("MoveTo", &[0.0, 0.0]), ("RelCubBezTo", &[1.0, 1.0, 1.0, 0.0, 0.0, 1.0])]));
    for size in [1.0e8, 1.0e160, f64::MAX] {
        assert!(curve(size).is_empty(), "{size:e}");
    }
    let far = curve(9.0e5);
    assert_eq!(far.len(), 1);
    // The curve is the same turned about its middle.
    let middle = far[0].middle().unwrap().at;
    assert!((middle - Point::new(4.5e5, 4.5e5)).hypot() < 1.0, "{middle:?}");
    assert!(read(shape(1, (0.0, 0.0, 1.0, 1.0), &[("MoveTo", &[0.0, 0.0]), ("LineTo", &[1.0e7, 1.0])])).is_empty(), "nor is a line");
}

/// A section the budget cannot pay for gives no segment, and says so.
#[test]
fn a_section_the_budget_cannot_pay_for_is_left_out_and_said() {
    let rows: Vec<(&str, Vec<f64>)> =
        std::iter::once(("MoveTo", vec![0.0, 0.0])).chain((0..399).map(|i| ("LineTo", vec![f64::from(i % 7), f64::from(i % 5)]))).collect();
    let rows: Vec<(&str, &[f64])> = rows.iter().map(|(kind, cells)| (*kind, cells.as_slice())).collect();
    let doc = page(shape(1, (0.0, 0.0, 7.0, 5.0), &rows));
    let (reader, at) = (Reader::new(&doc), ShapeRef { owner: Owner::Page(1), path: vec![0] });
    let mut budget = Budget::new();
    let mut whole = 0;
    let cut = (0..20).any(|_| {
        let (found, cut) = segments(&reader, &at, 1.0, &mut budget);
        whole += usize::from(!cut && found.len() > 300);
        cut
    });
    assert!(cut && whole == 10, "4,096 points pay for ten sections of 400 rows: {whole}");
}

#[test]
fn two_isometric_angles_half_a_turn_apart_are_one_line_and_a_quarter_turn_is_an_axis_to_the_bit() {
    let mut settings = SnapSettings::none();
    (settings.snap, settings.snap_extensions, settings.ext_isometric) = (true, true, true);
    settings.angles = crate::snap::Angles::new(&[0.0, 90.0, 180.0, 30.0, -150.0]).unwrap();
    let side = read(shape(1, (2.0, 3.0, 4.0, 2.0), &[("MoveTo", &[0.0, 0.0]), ("LineTo", &[4.0, 1.0])]));
    let mut offers = Offers { settings: &settings, shape: 1, out: Vec::new() };
    let near = side[0].nearest(Point::new(6.0, 4.0), 1.0, &mut 0, 10).unwrap();
    of_segment(&side[0], &near, &mut offers);
    let ways: Vec<Vec2> = offers.out.iter().filter_map(|o| if let Form::Line { way, .. } = o.form { Some(way) } else { None }).collect();
    assert_eq!(ways[..2], [Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)]);
    assert!((ways[2].atan2() - PI / 6.0).abs() < 1.0e-12 && ways.len() == 3);
}
