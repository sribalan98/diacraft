use kurbo::{Affine, BezPath, Circle, Shape as _};

use super::*;
use crate::draw::shapeops::runs::runs_of;

fn drawn(path: &BezPath) -> Run {
    runs_of(path).remove(0)
}

fn circle(x: f64, y: f64, r: f64) -> Run {
    drawn(&Circle::new((x, y), r).to_path(1.0e-9))
}

fn path(points: &[(f64, f64)]) -> Run {
    let mut points = points.iter().map(|p| Point::new(p.0, p.1));
    Run { start: points.next().unwrap(), segs: points.map(Seg::Line).collect() }
}

/// The closed path `run` told from its corner `k` on.
fn from_corner(run: &Run, k: usize) -> Run {
    let mut segs = run.segs.clone();
    segs.rotate_left(k);
    Run { start: run.segs[k - 1].end(), segs }
}

/// The path from the origin through `segs`, its arcs as the cubics that draw them.
fn curve(segs: Vec<Seg>) -> Run {
    drawn(&Run { start: Point::ORIGIN, segs }.path())
}

/// A closed path of two lines and a curve.
fn leaf() -> Run {
    curve(vec![Seg::Line(Point::new(2.0, 0.0)), Seg::Line(Point::new(2.0, 2.0)), bow((0.0, 0.0), 0.5)])
}

fn bow(to: (f64, f64), bow: f64) -> Seg {
    Seg::Arc { to: Point::new(to.0, to.1), bow }
}

#[test]
fn a_curve_drawn_again_in_either_direction_and_from_any_corner_is_left_out() {
    for one in [circle(1.0, 2.0, 1.0), leaf()] {
        let copies = [one.clone(), one.clone(), one.reversed(), from_corner(&one, 1), from_corner(&one, 2), from_corner(&one, 2).reversed()];
        assert_eq!(distinct(&copies).unwrap(), [one]);
    }
    let open = curve(vec![bow((3.0, 1.0), 0.5), Seg::Line(Point::new(4.0, 0.0))]);
    assert_eq!(distinct(&[open.clone(), open.reversed(), open.clone()]).unwrap(), [open]);
}

#[test]
fn a_circle_whose_cubics_begin_and_end_elsewhere_is_the_circle() {
    let one = circle(1.0, 2.0, 1.0);
    let turned = |degrees: f64| drawn(&(Affine::rotate_about(degrees.to_radians(), Point::new(1.0, 2.0)) * one.path()));
    let coarser = drawn(&Circle::new((1.0, 2.0), 1.0).to_path(1.0e-7));
    assert_ne!(coarser.segs.len(), one.segs.len());
    assert_eq!(distinct(&[one.clone(), turned(10.0), turned(180.0).reversed(), coarser]).unwrap(), [one]);
}

#[test]
fn a_curve_that_passes_its_start_twice_is_known_from_there() {
    let loops = |ways: [f64; 2]| curve(ways.iter().flat_map(|by| [bow((2.0 * by, 0.0), 1.0), bow((0.0, 0.0), 1.0)]).collect());
    let one = loops([1.0, -1.0]);
    assert_eq!(distinct(&[one.clone(), one.reversed(), loops([-1.0, 1.0])]).unwrap(), [one]);
}

#[test]
fn a_curve_with_a_tooth_that_another_has_not_is_another_curve() {
    let tooth = |high: f64| {
        let corners = [(0.9, 0.0), (1.0, high), (1.1, 0.0), (2.0, 0.0), (2.0, 2.0)].map(|(x, y)| Seg::Line(Point::new(x, y)));
        curve(corners.into_iter().chain([bow((0.0, 0.0), 0.5)]).collect())
    };
    let runs = [leaf(), tooth(0.5), tooth(0.0)];
    assert_eq!(distinct(&runs).unwrap(), runs[..2]);
    assert_eq!(distinct(&[tooth(0.5), leaf()]).unwrap().len(), 2);
}

#[test]
fn curves_in_one_box_that_go_other_ways_and_all_paths_of_lines_are_kept_in_their_order() {
    let square = path(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (0.0, 0.0)]);
    let half = |by: f64| curve(vec![bow((2.0, 2.0), by)]);
    let runs = [square.clone(), circle(1.0, 1.0, 1.0), leaf(), half(0.25), half(0.125), half(-0.25), square];
    assert_eq!(distinct(&runs).unwrap(), runs);
}

#[test]
fn a_curve_farther_off_than_the_closure_tolerance_is_another_curve() {
    let near = |by: f64| distinct(&[circle(0.0, 0.0, 1.0), circle(by, 0.0, 1.0)]).unwrap().len();
    assert_eq!((near(0.9 * MERGE), near(1.1 * MERGE)), (1, 2));
}
