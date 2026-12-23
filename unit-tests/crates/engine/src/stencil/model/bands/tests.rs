use diacraft_doc::{CellName, Section, Shape, Value};

use super::*;
use crate::stencil::meta::Units;
use crate::stencil::{MASTER_SHAPE_ID, all_masters, catalogue, master_shape};

/// The masters that hold such a path on purpose. The box round the words of the two Room measures, whose style has neither a line nor a fill (M13 of;
///for the architectural one), and the box of the two lists of a cross-functional flowchart, which shows
/// nothing of its own (M18 of).
const UNSEEN_ON_PURPOSE: [&str; 4] =
    ["dimensioning-engineering.room-measure", "dimensioning-architectural.room-measure", "xfunc.lane-list", "xfunc.phase-list"];

/// Whether `p` is inside the outlines by the even-odd rule.
fn inside(outlines: &[Vec<At>], p: At) -> bool {
    let crosses = outlines
        .iter()
        .flat_map(|run| run.iter().zip(run.iter().cycle().skip(1)))
        .filter(|(a, b)| (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1));
    crosses.count() % 2 == 1
}

fn lines(list: &[&[At]], width: f64, ends: Ends) -> Vec<Vec<At>> {
    let mut drawing = Drawing::default();
    for line in list {
        drawing.line(line.to_vec());
    }
    drawing.outlines(width, ends)
}

#[test]
fn where_two_bands_cross_the_crossing_is_covered_once() {
    let cross = lines(&[&[(0.0, 0.5), (1.0, 0.5)], &[(0.5, 0.0), (0.5, 1.0)]], 0.1, Ends::Flat);
    assert_eq!(cross.len(), 1, "one outline: {cross:?}");
    for p in [(0.5, 0.5), (0.52, 0.52), (0.2, 0.5), (0.5, 0.8)] {
        assert!(inside(&cross, p), "{p:?} is under a band");
    }
    assert!(!inside(&cross, (0.3, 0.3)), "between the arms");
}

#[test]
fn a_round_end_reaches_half_the_width_past_the_end_and_a_flat_one_does_not() {
    let line: &[At] = &[(0.2, 0.5), (0.8, 0.5)];
    let (round, flat) = (lines(&[line], 0.2, Ends::Round), lines(&[line], 0.2, Ends::Flat));
    assert!(inside(&round, (0.11, 0.5)) && inside(&round, (0.89, 0.5)));
    assert!(!inside(&flat, (0.19, 0.5)) && !inside(&flat, (0.81, 0.5)));
    assert!(inside(&flat, (0.5, 0.59)) && !inside(&flat, (0.5, 0.61)));
}

#[test]
fn a_dot_is_a_disc_as_wide_as_the_band() {
    let dot = lines(&[&[(0.5, 0.5), (0.5, 0.5)]], 0.2, Ends::Round);
    assert!(inside(&dot, (0.59, 0.5)) && inside(&dot, (0.5, 0.41)) && !inside(&dot, (0.58, 0.58)), "{dot:?}");
}

#[test]
fn a_bend_is_filled_on_its_outer_side_and_a_closed_line_leaves_its_middle_empty() {
    let square: &[At] = &[(0.2, 0.2), (0.8, 0.2), (0.8, 0.8), (0.2, 0.8), (0.2, 0.2)];
    let frame = lines(&[square], 0.1, Ends::Flat);
    assert_eq!(frame.len(), 2, "the outer and the inner side");
    // Past the corner on the diagonal, inside the half width round it.
    for p in [(0.17, 0.17), (0.83, 0.83), (0.2, 0.5)] {
        assert!(inside(&frame, p), "{p:?}");
    }
    assert!(!inside(&frame, (0.5, 0.5)) && !inside(&frame, (0.1, 0.1)));
}

#[test]
fn areas_are_filled_by_the_even_odd_rule_and_united_with_the_bands() {
    let square = |a: f64, b: f64| vec![(a, a), (b, a), (b, b), (a, b)];
    let mut drawing = Drawing::default();
    drawing.area(square(0.0, 1.0));
    drawing.area(square(0.3, 0.7));
    let ring = drawing.outlines(0.1, Ends::Round);
    assert!(inside(&ring, (0.1, 0.5)) && !inside(&ring, (0.5, 0.5)));
    drawing.line(vec![(0.0, 0.5), (1.0, 0.5)]);
    let barred = drawing.outlines(0.1, Ends::Flat);
    assert!(inside(&barred, (0.5, 0.5)) && inside(&barred, (0.1, 0.5)) && !inside(&barred, (0.5, 0.6)));
}

#[test]
fn an_arc_stays_on_its_circle_in_steps_of_at_most_15_degrees() {
    // Three quarters of the circle about (1, 1), and the same turned the other way.
    for (from, via, to) in [((2.0, 1.0), (0.0, 1.0), (1.0, 0.0)), ((1.0, 0.0), (0.0, 1.0), (2.0, 1.0))] {
        let places = arc(from, via, to);
        for (a, b) in places.iter().zip(places.iter().skip(1)) {
            assert!(((a.0 - 1.0).hypot(a.1 - 1.0) - 1.0).abs() < 1.0e-9, "{a:?}");
            let step = (a.0 - 1.0) * (b.0 - 1.0) + (a.1 - 1.0) * (b.1 - 1.0);
            assert!(step >= WIDEST_STEP - 1.0e-12, "{a:?} to {b:?}");
        }
        assert!(places.len() >= 19, "three quarters of a turn: {} places", places.len());
        assert!(places.iter().any(|p| (p.0 - via.0).hypot(p.1 - via.1) < 1.0e-9), "through {via:?}");
    }
    let round = ellipse((0.0, 0.0), (2.0, 1.0));
    assert_eq!(round.len(), 33);
    assert!(round.iter().all(|p| ((p.0 / 2.0).hypot(p.1) - 1.0).abs() < 1.0e-9));
}

/// Whether the flag `name` of `section` is set.
fn set(section: &Section, name: &str) -> bool {
    section.cells.get(&CellName::new(name)).and_then(|c| c.value.as_ref()).and_then(Value::number) == Some(1.0)
}

/// Whether the line of `shape`, which is `group` or one of its members, is off: by its own cell, or by the group's where the cell reads that one.
fn line_off(shape: &Shape, group: &Shape) -> bool {
    let Some(cell) = shape.sheet.cell("LinePattern") else { return false };
    let read = cell.formula.text();
    if !std::ptr::eq(shape, group) && read == Some(format!("Sheet.{MASTER_SHAPE_ID}!LinePattern").as_str()) {
        return line_off(group, group);
    }
    read == Some("0") || cell.value.as_ref().and_then(Value::number) == Some(0.0)
}

/// How many paths of `shape` and of its members are drawn by lines alone while the line is off, and are not hidden for good.
fn unseen(shape: &Shape, group: &Shape) -> usize {
    let own = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry" && !s.del);
    let lost = own.filter(|s| set(s, "NoFill") && !set(s, "NoLine") && !set(s, "NoShow")).count();
    let lost = if line_off(shape, group) { lost } else { 0 };
    lost + shape.children.iter().filter(|c| !c.del).map(|c| unseen(c, group)).sum::<usize>()
}

/// A master whose line is off shows its figure all the same: under `LinePattern` 0 a path that is drawn by strokes alone is never seen.
#[test]
fn no_master_of_any_stencil_draws_a_path_by_lines_alone_while_its_line_is_off() {
    catalogue::with_tables(|| {
        let mut seen = 0_usize;
        let mut blind = Vec::new();
        for spec in all_masters() {
            seen += 1;
            let lost = |units: Units| {
                let shape = master_shape(spec, units);
                unseen(&shape, &shape) > 0
            };
            if !UNSEEN_ON_PURPOSE.contains(&spec.id) && [Units::Us, Units::Metric].into_iter().any(lost) {
                blind.push(spec.id);
            }
        }
        assert!(seen > 3_000, "{seen}");
        assert!(blind.is_empty(), "{blind:#?}");
    });
}
