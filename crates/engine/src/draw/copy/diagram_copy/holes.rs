//! A shape's `Geometry` sections as the parts of its stencil: the filled ones first, then those with a line alone, each kind in the sections'
//! order.
//!
//! **A hole is one path.** DiaCraft fills the filled sections of a shape together by odd crossings and draw.io paints each figure over the one before (S-R15), so the sections that
//! share area are one `path`, its subpaths run so that a fill by winding number and one by odd crossings draw the same holes: a ring clockwise on the page, a hole in it the other way round.
//! Where subpaths cross, the rings are worked out as Combine does, and each section's line follows as a part of its own.
//!
//! **Bounded.** The elements of the outlines built and every pair of them looked at are paid for, and so is each call of the path library, in its own measure of the work
//! (`outline.rs`); a shape past what is left of a write's budgets is written as its box.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use craft_geom::{FillRule, PathData};
use craft_pathops::{Limits, PathfinderOp, Shape as PathShape, try_pathfinder_checked, try_unite_all_with, with_limits};
use diacraft_geom::GeomRow;
use diacraft_geom::kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape as _, Size, SvgArc, Vec2};
use diacraft_mxfile::write_stencil::{Figure, Paint, Part, Segment};

use super::arcs;
use super::outline::{self, RowBudget, Section, Step};
use crate::draw::shapeops::{PRECISION, may_cover_area};

/// An area in px² up to this is none: sections that only touch share nothing.
const NO_AREA: f64 = 0.25;

/// The radii of half an ellipse are written this much short, so that the reader's scaling of radii too small for their chord gives the half exactly, whatever the two decimals of the
/// file did to them.
const HALF_ARC: f64 = 0.999;

/// How near the cubics that stand for an arc stay to it, in px, where areas are measured.
const ARC_TOLERANCE: f64 = 0.01;

/// What the parts of one shape are made of: its shown sections and the walked steps of each, the size of its frame, the map from it to the stencil's px, whether the shape paints a fill and
/// a line at all, and the rounding of its corners.
pub(super) struct Drawn<'a> {
    pub sections: &'a [Section],
    pub walked: Vec<Option<Vec<Step>>>,
    pub size: Size,
    pub to_px: Affine,
    pub fill: bool,
    pub line: bool,
    pub rounding: f64,
}

/// A filled section: where it is among the sections, its rounded steps and its subpaths, each closed, and the box round them.
struct Filled {
    at: usize,
    steps: Vec<Step>,
    rings: Vec<Ring>,
    area: BezPath,
    around: Rect,
}

/// A closed subpath in the stencil's px, the box round it, and whether its section draws it open.
#[derive(Clone)]
struct Ring {
    segments: Vec<Segment>,
    path: BezPath,
    around: Rect,
    open: bool,
}

/// The parts of the stencil in painting order. `None` for an outline that cannot be written: the renderer gives no path, Combine refuses sections that cross, or the write's budget of
/// path work or of the library's is spent.
pub(super) fn parts(drawn: Drawn<'_>, budget: &RowBudget) -> Option<Vec<Part>> {
    let Drawn { sections, walked, size, to_px, fill, line, rounding } = drawn;
    let mut filled = Vec::new();
    // The parts that draw a line and fill nothing, by the section each is of.
    let mut lined: Vec<(usize, Part)> = Vec::new();
    for (at, (section, steps)) in sections.iter().zip(walked).enumerate() {
        let steps = outline::rounded(steps?, rounding);
        if fill && !section.no_fill && draws(&steps) {
            let rings = rings(section, &steps, to_px, budget)?;
            let area = together(&rings);
            let around = area.bounding_box();
            filled.push(Filled { at, steps, rings, area, around });
        } else {
            lined.extend(outline::part(section, &steps, size, to_px, false, line).map(|part| (at, part)));
        }
    }
    let mut out = Vec::new();
    for set in sets(&filled, budget)? {
        if let [only] = set.as_slice()
            && let [ring] = only.rings.as_slice()
            && !crosses_itself(ring, budget)?
        {
            out.extend(sections.get(only.at).and_then(|section| outline::part(section, &only.steps, size, to_px, true, line)));
            continue;
        }
        let mut rings: Vec<Ring> = set.iter().flat_map(|member| member.rings.iter().cloned()).collect();
        let (crossing, mut inside) = nesting(&rings, budget)?;
        if crossing {
            rings = odd_crossings(&rings, budget)?;
            inside = nesting(&rings, budget)?.1;
        }
        turn(&mut rings, &inside);
        // The one path is lined as a whole only where every section has a line and every subpath is a section's own and closed.
        let has_line = |member: &&Filled| line && sections.get(member.at).is_some_and(|section| !section.no_line);
        let whole = !crossing && set.iter().all(has_line) && rings.iter().all(|ring| !ring.open);
        let paint = if whole { Paint::FillStroke } else { Paint::Fill };
        out.push(Part { figure: Figure::Path(rings.into_iter().flat_map(|ring| ring.segments).collect()), paint });
        if !whole {
            for member in set {
                let section = sections.get(member.at);
                let part = section.and_then(|section| outline::part(section, &member.steps, size, to_px, false, line));
                lined.extend(part.map(|part| (member.at, part)));
            }
        }
    }
    lined.sort_by_key(|(at, _)| *at);
    out.extend(lined.into_iter().map(|(_, part)| part));
    Some(out)
}

/// Whether the steps draw anything.
fn draws(steps: &[Step]) -> bool {
    steps.iter().any(|step| !matches!(step, Step::Move(_) | Step::Close))
}

/// The subpaths of a section, each closed, their elements paid for as they are built. A section that is one `Ellipse` is two halves of it.
fn rings(section: &Section, steps: &[Step], to_px: Affine, budget: &RowBudget) -> Option<Vec<Ring>> {
    let halved = match section.rows.as_slice() {
        [GeomRow::Ellipse { x, y, first_x, first_y, second_x, second_y }] => {
            Some(halves(Point::new(*x, *y), Point::new(*first_x, *first_y), Point::new(*second_x, *second_y)))
        }
        _ => None,
    };
    let steps = halved.as_deref().unwrap_or(steps);
    let subpaths = steps.chunk_by(|_, next| !matches!(next, Step::Move(_))).filter(|sub| draws(sub));
    subpaths
        .map(|sub| {
            let made = ring(outline::segments(sub, to_px));
            budget.take_path(made.path.elements().len())?;
            Some(made)
        })
        .collect()
}

/// An ellipse as a start, two half-ellipse arcs and a close, from its centre and the ends of two conjugate half-diameters.
fn halves(center: Point, first: Point, second: Point) -> Vec<Step> {
    let (one, other) = (first - center, second - center);
    // The axes of `one cos t + other sin t`: the eigenvalues of the sum of the two squares are the squares of the radii.
    let xx = one.x * one.x + other.x * other.x;
    let xy = one.x * one.y + other.x * other.y;
    let yy = one.y * one.y + other.y * other.y;
    let (mean, half) = (f64::midpoint(xx, yy), ((xx - yy) / 2.0).hypot(xy));
    let (major, minor) = ((mean + half).max(0.0).sqrt(), (mean - half).max(0.0).sqrt());
    let rotation = 0.5 * (2.0 * xy).atan2(xx - yy);
    let end = Vec2::new(rotation.cos(), rotation.sin()) * major;
    let sweep = if one.cross(other) < 0.0 { -PI } else { PI };
    let radii = Vec2::new(major, minor) * HALF_ARC;
    let arc = |to: Point| Step::Arc { to, radii, rotation, sweep };
    vec![Step::Move(center + end), arc(center - end), arc(center + end), Step::Close]
}

/// A subpath closed: an open one by a straight line, which is all a fill needs.
fn ring(mut segments: Vec<Segment>) -> Ring {
    let open = !matches!(segments.last(), Some(Segment::Close));
    if open {
        segments.push(Segment::Close);
    }
    let path = path_of(&segments);
    let around = path.bounding_box();
    Ring { segments, path, around, open }
}

/// Where a segment ends; `None` for a close.
fn end(segment: &Segment) -> Option<Point> {
    match *segment {
        Segment::Move { x, y } | Segment::Line { x, y } | Segment::Arc { x, y, .. } => Some(Point::new(x, y)),
        Segment::Quad { x2, y2, .. } => Some(Point::new(x2, y2)),
        Segment::Curve { x3, y3, .. } => Some(Point::new(x3, y3)),
        Segment::Close => None,
    }
}

/// The segments as a path, arcs as cubics, for the areas.
fn path_of(segments: &[Segment]) -> BezPath {
    let mut path = BezPath::new();
    let mut pen = Point::ORIGIN;
    for segment in segments {
        match *segment {
            Segment::Move { x, y } => path.move_to((x, y)),
            Segment::Line { x, y } => path.line_to((x, y)),
            Segment::Quad { x1, y1, x2, y2 } => path.quad_to((x1, y1), (x2, y2)),
            Segment::Curve { x1, y1, x2, y2, x3, y3 } => path.curve_to((x1, y1), (x2, y2), (x3, y3)),
            Segment::Arc { rx, ry, rotation, large, sweep, x, y } => {
                let to = Point::new(x, y);
                let arc = SvgArc { from: pen, to, radii: Vec2::new(rx, ry), x_rotation: rotation.to_radians(), large_arc: large, sweep };
                match arcs::usable(&arc, ARC_TOLERANCE) {
                    Some((arc, tolerance)) => arc.to_cubic_beziers(tolerance, |a, b, c| path.curve_to(a, b, c)),
                    None => path.line_to(to),
                }
            }
            Segment::Close => path.close_path(),
        }
        pen = end(segment).unwrap_or(pen);
    }
    path
}

/// The rings as one path.
fn together(rings: &[Ring]) -> BezPath {
    let mut all = BezPath::new();
    for element in rings.iter().flat_map(|ring| ring.path.elements()) {
        all.push(*element);
    }
    all
}

/// The area two fills share, each by odd crossings, in px², each given with the box round it. The pair is paid for whether or not the boxes meet. `None` past the write's
/// budgets, or where the path library refuses.
fn common((a, around_a): (&BezPath, Rect), (b, around_b): (&BezPath, Rect), budget: &RowBudget) -> Option<f64> {
    budget.take_path(1)?;
    if around_a.intersect(around_b).area() <= NO_AREA {
        return Some(0.0);
    }
    let elements = a.elements().len().saturating_add(b.elements().len());
    budget.take_path(elements)?;
    let shape = |path: &BezPath, key| PathShape::new(PathData::from_bezpath(path), FillRule::EvenOdd, key);
    let shapes = [shape(a, 0), shape(b, 1)];
    let made = with_limits(budget.sweep(elements)?, || try_pathfinder_checked(PathfinderOp::Intersect, &shapes, PRECISION)).ok()?;
    Some(made.iter().map(|shape| shape.path.to_bezpath().area().abs()).sum())
}

/// The boundary of what `path` fills by odd crossings, as the path library lays it out within `limits`; `None` where it refuses.
fn boundary(path: &BezPath, limits: Limits) -> Option<BezPath> {
    let data = PathData::from_bezpath(path);
    with_limits(limits, || try_unite_all_with(&[(&data, FillRule::EvenOdd)], PRECISION)).ok().map(|united| united.to_bezpath())
}

/// Whether a ring crosses itself: the area odd crossings fill is not the area its line goes round. A ring the library refuses is taken not to. `None` past the write's budgets.
fn crosses_itself(ring: &Ring, budget: &RowBudget) -> Option<bool> {
    if !may_cover_area(&ring.path) {
        return Some(false);
    }
    let elements = ring.path.elements().len();
    budget.take_path(elements)?;
    let filled = boundary(&ring.path, budget.sweep(elements)?);
    Some(filled.is_some_and(|filled| (filled.area().abs() - ring.path.area().abs()).abs() > NO_AREA))
}

/// The filled sections in sets, each set those that share area, directly or through others: in the order of their first sections.
fn sets<'a>(filled: &'a [Filled], budget: &RowBudget) -> Option<Vec<Vec<&'a Filled>>> {
    let mut of: Vec<usize> = (0..filled.len()).collect();
    for (j, later) in filled.iter().enumerate() {
        for (i, earlier) in filled.iter().enumerate().take(j) {
            let (Some(&a), Some(&b)) = (of.get(i), of.get(j)) else { continue };
            if a != b && common((&earlier.area, earlier.around), (&later.area, later.around), budget)? > NO_AREA {
                for held in of.iter_mut().filter(|held| **held == a.max(b)) {
                    *held = a.min(b);
                }
            }
        }
    }
    let mut sets: BTreeMap<usize, Vec<&Filled>> = BTreeMap::new();
    for (member, set) in filled.iter().zip(of) {
        sets.entry(set).or_default().push(member);
    }
    Some(sets.into_values().collect())
}

/// Whether some ring crosses itself or another, and for each ring the number of others it lies in.
fn nesting(rings: &[Ring], budget: &RowBudget) -> Option<(bool, Vec<usize>)> {
    let areas: Vec<f64> = rings.iter().map(|ring| ring.path.area().abs()).collect();
    let mut crossing = false;
    let mut inside = vec![0_usize; rings.len()];
    for (j, (later, &its)) in rings.iter().zip(&areas).enumerate() {
        crossing |= crosses_itself(later, budget)?;
        for (i, (earlier, &area)) in rings.iter().zip(&areas).enumerate().take(j) {
            let shared = common((&earlier.path, earlier.around), (&later.path, later.around), budget)?;
            if shared <= NO_AREA {
                continue;
            }
            if shared < area.min(its) - NO_AREA {
                crossing = true;
            } else if let Some(deeper) = inside.get_mut(if area < its - NO_AREA { i } else { j }) {
                // The smaller lies in the larger, and of two alike the later in the earlier.
                *deeper += 1;
            }
        }
    }
    Some((crossing, inside))
}

/// The rings of the area that odd crossings fill, as Combine works it out.
fn odd_crossings(rings: &[Ring], budget: &RowBudget) -> Option<Vec<Ring>> {
    let all = together(rings);
    let elements = all.elements().len();
    budget.take_path(elements)?;
    let filled = boundary(&all, budget.sweep(elements)?)?;
    let subpaths = filled.elements().chunk_by(|_, next| !matches!(next, PathEl::MoveTo(_)));
    Some(subpaths.map(|sub| ring(sub.iter().map(segment_of).collect())).collect())
}

/// An element of a path as a stencil's segment.
fn segment_of(element: &PathEl) -> Segment {
    match *element {
        PathEl::MoveTo(p) => Segment::Move { x: p.x, y: p.y },
        PathEl::LineTo(p) => Segment::Line { x: p.x, y: p.y },
        PathEl::QuadTo(c, p) => Segment::Quad { x1: c.x, y1: c.y, x2: p.x, y2: p.y },
        PathEl::CurveTo(a, b, p) => Segment::Curve { x1: a.x, y1: a.y, x2: b.x, y2: b.y, x3: p.x, y3: p.y },
        PathEl::ClosePath => Segment::Close,
    }
}

/// Each ring the way round its depth asks: clockwise on the page (y down) inside an even number of rings, the other way round inside an odd one.
fn turn(rings: &mut [Ring], inside: &[usize]) {
    for (ring, depth) in rings.iter_mut().zip(inside) {
        let area = ring.path.area();
        if area != 0.0 && (area > 0.0) != depth.is_multiple_of(2) {
            ring.segments = reversed(&ring.segments);
        }
    }
}

/// A closed subpath from its end to its start, beginning where it began.
fn reversed(segments: &[Segment]) -> Vec<Segment> {
    let Some((&Segment::Move { x, y }, rest)) = segments.split_first() else { return segments.to_vec() };
    let start = Point::new(x, y);
    let mut pen = start;
    let drawn = rest.strip_suffix(&[Segment::Close]).unwrap_or(rest);
    let held: Vec<(&Segment, Point)> = drawn
        .iter()
        .map(|segment| {
            let from = pen;
            pen = end(segment).unwrap_or(pen);
            (segment, from)
        })
        .collect();
    let mut out = vec![Segment::Move { x, y }];
    // The closing line, run back.
    if pen.distance(start) > 1.0e-9 {
        out.push(Segment::Line { x: pen.x, y: pen.y });
    }
    out.extend(held.into_iter().rev().map(|(segment, to)| run_back(segment, to)));
    // A last line to the start is the close itself.
    if matches!(out.last(), Some(Segment::Line { .. })) {
        out.pop();
    }
    out.push(Segment::Close);
    out
}

/// The segment run from its end back to `to`, where it began.
fn run_back(segment: &Segment, to: Point) -> Segment {
    match *segment {
        Segment::Move { .. } | Segment::Line { .. } => Segment::Line { x: to.x, y: to.y },
        Segment::Quad { x1, y1, .. } => Segment::Quad { x1, y1, x2: to.x, y2: to.y },
        Segment::Curve { x1, y1, x2, y2, .. } => Segment::Curve { x1: x2, y1: y2, x2: x1, y2: y1, x3: to.x, y3: to.y },
        Segment::Arc { rx, ry, rotation, large, sweep, .. } => Segment::Arc { rx, ry, rotation, large, sweep: !sweep, x: to.x, y: to.y },
        Segment::Close => Segment::Close,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/diagram_copy/holes/tests.rs"]
mod tests;
