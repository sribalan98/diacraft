//! Connectors between the same two ends, drawn beside each other for an importer.
//!
//! The route of a connector depends on its ends alone, so connectors between the same two ends lie on each other, and so do their labels. Of such a bundle the first keeps its route; the
//! others run on either side of it in turn, or each farther out round a loop, with room for their labels. They are set to reroute as needed, so that they stay apart when a shape moves.

mod lanes;

use self::lanes::Lanes;

use std::collections::HashSet;

use diacraft_doc::{CellAddr, CellEdit, Document, SheetRef, Value};

use crate::draw::connectors::{Planned, plan_route, write_planned};
use crate::draw::read::Reader;
use crate::draw::reroute::{EndIndex, Reroute, ToRoute};
use crate::draw::route::{Dir, P, tidy};
use crate::draw::scan::Located;
use crate::draw::{Problem, jumps, label, settle, write_cells};
use crate::drawiofile::room;

/// How nearly level or upright a leg is, in drawing units.
const LEVEL: f64 = 1.0e-6;

/// Most connectors of one bundle that are drawn beside each other. The rest lie on the first.
const MOST: usize = 64;

/// A connector of a bundle, and the width and height of its label in drawing units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Beside {
    pub(crate) id: u32,
    pub(crate) label: P,
}

/// The way a route goes, as far as running beside it asks.
#[derive(Clone, Debug, PartialEq)]
enum Course {
    /// From `begin` to `end`, which face each other: along `way`, or straight from one to the other when there is no axis they leave along.
    Facing { begin: P, end: P, way: Option<Dir> },
    /// Out of one end the way `out`, round, and into the other from the side `back` is on, with every corner outside.
    Round { corners: Vec<P>, out: Dir, back: Dir },
}

impl Course {
    /// The course of the route through `points`. `None` for one that nothing is put beside.
    fn of(points: &[P]) -> Option<Course> {
        let [begin, second, ..] = *points else { return None };
        let [.., before, end] = *points else { return None };
        let (first, last) = (leg(begin, second), leg(before, end));
        if points.len() == 2 {
            return Some(Course::Facing { begin, end, way: first });
        }
        let (out, into) = (first?, last?);
        if out == into {
            let (x, y) = out.vector();
            let ahead = (end.0 - begin.0) * x + (end.1 - begin.1) * y;
            return (ahead > 0.0).then_some(Course::Facing { begin, end, way: Some(out) });
        }
        // Two ends on one side, or a loop between two sides of a shape.
        let round = if into == out.opposite() { points.len() == 4 } else { points.len() == 5 };
        round.then(|| Course::Round { corners: points.to_vec(), out, back: into.opposite() })
    }

    /// The room a label of the size `label` takes across the course.
    fn across(&self, (width, height): P) -> f64 {
        match self {
            Course::Facing { begin, end, way: None } => {
                let normal = normal(*begin, *end);
                normal.0.abs() * width + normal.1.abs() * height
            }
            Course::Facing { way: Some(way), .. } if !way.horizontal() => width,
            Course::Facing { .. } => height,
            Course::Round { corners, .. } => {
                let upright = corners.get(1).zip(corners.get(2)).is_some_and(|(a, b)| (a.0 - b.0).abs() < LEVEL);
                if upright { width } else { height }
            }
        }
    }

    /// The corners of a route that runs `by` from this one, between the same ends: to the right of it or above it, or outside it.
    fn aside(&self, by: f64) -> Vec<P> {
        match self {
            Course::Facing { begin, end, way: None } => {
                let (begin, end, normal) = (*begin, *end, normal(*begin, *end));
                let at = |share: f64| (begin.0 + (end.0 - begin.0) * share + normal.0 * by, begin.1 + (end.1 - begin.1) * share + normal.1 * by);
                vec![begin, at(0.25), at(0.75), end]
            }
            Course::Facing { begin, end, way: Some(way) } => {
                // The work is done for a level course; an upright one is the same with the axes swapped.
                let swap = |p: P| if way.horizontal() { p } else { (p.1, p.0) };
                let (b, e) = (swap(*begin), swap(*end));
                let quarter = (e.0 - b.0) / 4.0;
                let (leaves, arrives, line) = (b.0 + quarter, e.0 - quarter, (b.1 + e.1) / 2.0 + by);
                tidy([b, (leaves, b.1), (leaves, line), (arrives, line), (arrives, e.1), e].map(swap).to_vec())
            }
            Course::Round { corners, out, back } => {
                let last = corners.len().saturating_sub(1);
                let (out, back) = (out.vector(), back.vector());
                let turns = |at: usize| -> P {
                    // The corners by each end go out of it, and the one between two sides goes both ways.
                    let (from_begin, from_end) = if last == 3 { (at == 1, at == 2) } else { (at <= 2, at >= 2) };
                    let share = |yes: bool, (x, y): P| if yes { (x * by, y * by) } else { (0.0, 0.0) };
                    let (a, b) = (share(from_begin, out), share(from_end, back));
                    (a.0 + b.0, a.1 + b.1)
                };
                let move_corner = |(at, corner): (usize, &P)| {
                    let turn = if at == 0 || at == last { (0.0, 0.0) } else { turns(at) };
                    (corner.0 + turn.0, corner.1 + turn.1)
                };
                corners.iter().enumerate().map(move_corner).collect()
            }
        }
    }
}

/// Draws the connectors of each of `bundles`, which are routed and have the same two ends, beside each other. The page is as it was where this refuses.
pub(crate) fn set_beside(doc: &mut Document, page: u32, bundles: &[Vec<Beside>]) -> Result<(), Problem> {
    let before = doc.clone();
    let _snapshot = room::snapshot(&before);
    let done = write(doc, &before, page, bundles);
    if done.is_err() {
        *doc = before;
    }
    done
}

fn write(doc: &mut Document, before: &Document, page: u32, bundles: &[Vec<Beside>]) -> Result<(), Problem> {
    let mut plans = plan(doc, page, bundles)?;
    if plans.is_empty() {
        return Ok(());
    }
    let labels: Vec<_> = {
        let (reader, old) = (Reader::new(doc), Reader::new(before));
        plans.iter().flat_map(|plan| label::writes_for(&reader, &plan.at, &plan.routed, plan.routed.ours, Some(&old))).collect()
    };
    let setting = CellAddr::direct("ConFixedCode");
    let mut written: Vec<_> = labels.iter().map(|(sheet, cell)| (sheet.clone(), cell.addr.clone())).collect();
    let mut settings = Vec::with_capacity(plans.len());
    for plan in &plans {
        let sheet = SheetRef::Shape(plan.at.clone());
        written.push((sheet.clone(), setting.clone()));
        settings.push((sheet, setting.clone(), CellEdit::Value(Value::from_text(&Reroute::AsNeeded.code().to_string()))));
    }
    write_planned(doc, page, &mut plans)?;
    label::write(doc, labels)?;
    write_cells(doc, settings)?;
    room::observe(doc)?;
    let ids: Vec<u32> = plans.iter().map(|plan| plan.id).collect();
    jumps::refresh(doc, before, page, &ids, false)?;
    let at: Vec<_> = plans.into_iter().map(|plan| plan.at).collect();
    settle::recalculate_written(doc, page, &at, written)
}

/// The new routes of the connectors that are not the first of their bundle.
fn plan(doc: &Document, page: u32, bundles: &[Vec<Beside>]) -> Result<Vec<Planned>, Problem> {
    let ids: HashSet<u32> = bundles.iter().flat_map(|bundle| bundle.iter().take(MOST)).map(|one| one.id).collect();
    let mut located = Located::default();
    located.find(doc, page, ids.iter().copied())?;
    let mut index = EndIndex::new(doc, page, &ids, &mut located)?;
    let reader = Reader::new(doc);
    let mut plans = Vec::new();
    for bundle in bundles {
        let mut lanes = Lanes::default();
        for one in bundle.iter().take(MOST) {
            let Some(at) = located.get(&one.id) else { continue };
            let next = ToRoute { id: one.id, check: true, was: None };
            let Some(route) = plan_route(&reader, page, &next, at, &mut index, &located, None)? else { continue };
            let Some(course) = Course::of(&route.routed.points) else { continue };
            let aside = lanes.next(&course, one.label);
            if aside != 0.0
                && let Some(moved) = route.along(&reader, page, course.aside(aside))
            {
                plans.push(moved);
            }
        }
    }
    Ok(plans)
}

/// The axis the leg from `a` to `b` is on and its way, for a level or an upright leg.
fn leg(a: P, b: P) -> Option<Dir> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    if dx.abs() < LEVEL || dy.abs() < LEVEL { Dir::from_vector(dx, dy) } else { None }
}

/// The way across the line from `a` to `b`, the same for the line from `b` to `a`: to the right, or up for a level line.
fn normal(a: P, b: P) -> P {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx.hypot(dy);
    if length <= f64::EPSILON {
        return (1.0, 0.0);
    }
    let (x, y) = (dy / length, -dx / length);
    if x > 0.0 || (x == 0.0 && y > 0.0) { (x, y) } else { (-x, -y) }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/beside/tests.rs"]
mod tests;
