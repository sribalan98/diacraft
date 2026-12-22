use super::super::*;
use super::*;
use crate::read::elements::geometry::tests::*;

#[test]
fn numbers_run_together_and_flags_compress() {
    let mut budget = Budget::new(100);
    let sections = path("M0,0L10-5.5.5 1Z", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().unwrap();
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0].rows.len(), 4);
    let arcs = path("M0 5a5 5 0 0110 0", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().unwrap();
    assert!(matches!(arcs[0].rows[1], Row::RelEllipticalArcTo { .. }));
    assert!(path("M0 0 L", &vb(1.0, 1.0), (1.0, 1.0), &mut budget).unwrap().is_err());
    assert!(path("Q 1", &vb(1.0, 1.0), (1.0, 1.0), &mut budget).unwrap().is_err());
    assert!(path("M0 0 L1 1 Z 2 2", &vb(1.0, 1.0), (1.0, 1.0), &mut budget).unwrap().is_err(), "no numbers after Z");
}

#[test]
fn numbers_take_exponents_and_signs_as_svg_writes_them() {
    let mut budget = Budget::new(100);
    let sections = path("M0 0 L1e1 5E-1 l-2.5e+0,+1.5", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().unwrap();
    let rows = &sections[0].rows;
    assert_eq!(rows[1], Row::RelLineTo(1.0, 1.0 - 0.05));
    assert_eq!(rows[2], Row::RelLineTo(0.75, 1.0 - 0.2));
    // An `e` with no digits after it is not an exponent.
    assert!(path("M0 0 L1e 2", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().is_err());
    // A fraction of several digits is one number.
    let sections = path("M0 0 L2.375 7.5", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().unwrap();
    assert_eq!(sections[0].rows[1], Row::RelLineTo(0.2375, 1.0 - 0.75));
}

#[test]
fn pairs_after_a_move_are_lines() {
    let mut budget = Budget::new(100);
    let absolute = path("M0 0 10 0 10 10", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().unwrap();
    assert_eq!(absolute.len(), 1);
    assert_eq!(absolute[0].rows, vec![Row::RelMoveTo(0.0, 1.0), Row::RelLineTo(1.0, 1.0), Row::RelLineTo(1.0, 0.0)]);
    let relative = path("m1 1 2 0 0 2", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().unwrap();
    assert_eq!(relative[0].rows, vec![Row::RelMoveTo(0.1, 0.9), Row::RelLineTo(0.3, 0.9), Row::RelLineTo(0.3, 0.7)]);
    assert!(relative[0].no_fill, "open");
}

/// Asserts a row's numbers within 1E-12, whatever its kind.
fn near(row: &Row, want: &Row) {
    let numbers = |r: &Row| -> Vec<f64> {
        match *r {
            Row::RelMoveTo(x, y) | Row::RelLineTo(x, y) => vec![x, y],
            Row::RelCubBezTo { x, y, a, b, c, d } => vec![x, y, a, b, c, d],
            Row::RelQuadBezTo { x, y, a, b } => vec![x, y, a, b],
            Row::RelEllipticalArcTo { x, y, a, b, .. } => vec![x, y, a, b],
        }
    };
    assert_eq!(std::mem::discriminant(row), std::mem::discriminant(want), "{row:?} is not {want:?}");
    for (got, w) in numbers(row).iter().zip(numbers(want)) {
        assert!((got - w).abs() < 1e-12, "{row:?} is not {want:?}");
    }
}

#[test]
fn every_command_absolute_and_relative_with_the_reflections() {
    let mut budget = Budget::new(100);
    let rows = &path("M0 0 H5 V5 h1 v1 C1 2 3 4 5 6 S7 8 9 10 Q1 1 2 2 T3 3", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().unwrap()[0].rows;
    let want = [
        Row::RelMoveTo(0.0, 1.0),
        Row::RelLineTo(0.5, 1.0),
        Row::RelLineTo(0.5, 0.5),
        Row::RelLineTo(0.6, 0.5),
        Row::RelLineTo(0.6, 0.4),
        Row::RelCubBezTo { x: 0.5, y: 0.4, a: 0.1, b: 0.8, c: 0.3, d: 0.6 },
        Row::RelCubBezTo { x: 0.9, y: 0.0, a: 0.7, b: 0.2, c: 0.7, d: 0.2 },
        Row::RelQuadBezTo { x: 0.2, y: 0.8, a: 0.1, b: 0.9 },
        Row::RelQuadBezTo { x: 0.3, y: 0.7, a: 0.3, b: 0.7 },
    ];
    assert_eq!(rows.len(), want.len());
    for (row, w) in rows.iter().zip(&want) {
        near(row, w);
    }
    let rows = &path("M10 10 c1 1 2 2 3 3 s1 1 2 2 q1 1 2 2 t1 1", &vb(20.0, 20.0), (1.0, 1.0), &mut budget).unwrap().unwrap()[0].rows;
    let s = |v: f64| v / 20.0;
    let f = |v: f64| 1.0 - v / 20.0;
    let want = [
        Row::RelMoveTo(s(10.0), f(10.0)),
        Row::RelCubBezTo { x: s(13.0), y: f(13.0), a: s(11.0), b: f(11.0), c: s(12.0), d: f(12.0) },
        Row::RelCubBezTo { x: s(15.0), y: f(15.0), a: s(14.0), b: f(14.0), c: s(14.0), d: f(14.0) },
        Row::RelQuadBezTo { x: s(17.0), y: f(17.0), a: s(16.0), b: f(16.0) },
        Row::RelQuadBezTo { x: s(18.0), y: f(18.0), a: s(18.0), b: f(18.0) },
    ];
    for (row, w) in rows.iter().zip(&want) {
        near(row, w);
    }
    // A `S` or `T` with no curve before it takes the pen as its first control.
    let rows = &path("M0 0 S2 2 4 0 T8 0", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().unwrap()[0].rows;
    near(&rows[1], &Row::RelCubBezTo { x: 0.4, y: 1.0, a: 0.0, b: 1.0, c: 0.2, d: 0.8 });
    near(&rows[2], &Row::RelQuadBezTo { x: 0.8, y: 1.0, a: 0.4, b: 1.0 });
}

#[test]
fn the_budget_is_charged_per_command() {
    let mut budget = Budget::new(3);
    assert!(path("M0 0 L1 1 L2 2 L3 3", &vb(1.0, 1.0), (1.0, 1.0), &mut budget).is_err());
    let mut budget = Budget::new(4);
    assert!(path("M0 0 L1 1 2 2 3 3", &vb(1.0, 1.0), (1.0, 1.0), &mut budget).unwrap().is_ok());
}
