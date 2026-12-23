//! The path and the label of a one-dimensional shape, carried from the frame the shape had to the one it has, so that they stay where they lie on
//! the page: Reverse Ends turns the frame over (`reverse.rs`), and a line sized by its ends has another one once it leaves a turned group
//! (`draw/group/lift/along.rs`).
//!
//! The rows are read once, moved by a map and written as numbers in the shape's own frame, as a route is (`route/rows.rs`). At most [`MAX_SECTIONS`]
//! sections of [`MAX_SHAPE_ROWS`] rows are read for a shape, within what the caller's call may read; a path that holds a row of another kind, or more
//! of them, is left as it is ([`Path::Kept`]).

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, EffectiveRow, FormulaSlot, Row, RowKey, SectionKey, ShapeRef, SheetRef, Value};
use diacraft_geom::GeomRow;
use kurbo::{Affine, Point};

use crate::draw::label;
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::draw::rows::{BOW_UNIT, length, plain, polyline_text, put};
use crate::draw::shapeops::{CRow, carry};
use crate::stencil::number_text;

/// The most rows one section of a shape's path may have to be carried.
const MAX_SHAPE_ROWS: usize = crate::draw::hand::MAX_ROWS;

/// The most `Geometry` sections a shape may have to have its path carried.
const MAX_SECTIONS: usize = 16;

/// How far two coordinates, knots or ratios may be and be the same.
pub(in crate::draw) const SAME: f64 = 1.0e-9;

/// One `Geometry` section of a shape as it was, and what it takes to write it again.
pub(in crate::draw) struct OldSection {
    pub(in crate::draw) key: SectionKey,
    pub(in crate::draw) rows: Vec<GeomRow>,
    /// The `IX` of the rows the shape's master gives the section, so that rows the new path does not use do not stay in the merge.
    pub(in crate::draw) inherited: Option<Vec<u32>>,
    /// Whether the last row's `X` was a formula (a file's fixed route has `Width*1` there).
    pub(in crate::draw) follows_width: bool,
    /// Whether every row says where it ends in numbers, the `X` of the last apart: a route, and no path that follows the size by its formulas.
    pub(in crate::draw) in_numbers: bool,
}

/// The path of a shape as it was, or why it is kept.
pub(in crate::draw) enum Path {
    /// The sections of the path, in order.
    Sections(Vec<OldSection>),
    /// Left as it is.
    Kept,
}

/// The rows a `Geometry` section is given: its `IX`, the rows, and the `IX` of the rows its master gives it.
pub(in crate::draw) struct NewSection {
    pub(in crate::draw) ix: Option<u32>,
    pub(in crate::draw) rows: Vec<Arc<Row>>,
    pub(in crate::draw) inherited: Option<Vec<u32>>,
}

/// The geometry crate's rows as the path of a shape can be carried: `Ellipse`, `InfiniteLine`, the spline rows and the relative Bezier rows are not carried over, and a
/// constructor that cannot be read is not guessed.
fn can_be_carried(rows: &[GeomRow]) -> bool {
    rows.iter().all(|row| match row {
        GeomRow::MoveTo { .. }
        | GeomRow::RelMoveTo { .. }
        | GeomRow::LineTo { .. }
        | GeomRow::RelLineTo { .. }
        | GeomRow::ArcTo { .. }
        | GeomRow::EllipticalArcTo { .. }
        | GeomRow::RelEllipticalArcTo { .. } => true,
        GeomRow::PolylineTo { polyline, .. } => polyline.is_some(),
        GeomRow::NurbsTo { nurbs, .. } => nurbs.is_some(),
        GeomRow::SplineStart { .. }
        | GeomRow::SplineKnot { .. }
        | GeomRow::RelCubBezTo { .. }
        | GeomRow::RelQuadBezTo { .. }
        | GeomRow::Ellipse { .. }
        | GeomRow::InfiniteLine { .. } => false,
    })
}

/// The point a row of a path ends at, for the rows a path can be carried with.
pub(in crate::draw) fn end_of(row: &CRow) -> Option<Point> {
    match row {
        CRow::Move(to)
        | CRow::Line(to)
        | CRow::Arc { to, .. }
        | CRow::EllipticalArc { to, .. }
        | CRow::Polyline { to, .. }
        | CRow::Nurbs { to, .. } => Some(*to),
        CRow::Ellipse { .. } | CRow::Cubic { .. } | CRow::Quad { .. } | CRow::SplineStart { .. } | CRow::SplineKnot { .. } => None,
    }
}

fn near_point(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() < SAME && (a.y - b.y).abs() < SAME
}

/// Whether two rows are the same row, to a billionth.
fn same_row(a: &CRow, b: &CRow) -> bool {
    match (a, b) {
        (CRow::Move(p), CRow::Move(q)) | (CRow::Line(p), CRow::Line(q)) => near_point(*p, *q),
        (CRow::Arc { to, bow }, CRow::Arc { to: to2, bow: bow2 }) => near_point(*to, *to2) && (bow - bow2).abs() < SAME,
        (CRow::EllipticalArc { to, mid, angle, ratio }, CRow::EllipticalArc { to: to2, mid: mid2, angle: angle2, ratio: ratio2 }) => {
            near_point(*to, *to2) && near_point(*mid, *mid2) && (angle - angle2).abs() < SAME && (ratio - ratio2).abs() < SAME
        }
        (CRow::Polyline { to, points }, CRow::Polyline { to: to2, points: points2 }) => {
            near_point(*to, *to2) && points.len() == points2.len() && points.iter().zip(points2).all(|(p, q)| near_point(*p, *q))
        }
        (
            CRow::Nurbs { to, knots, last_knot, degree, points },
            CRow::Nurbs { to: to2, knots: knots2, last_knot: last2, degree: degree2, points: points2 },
        ) => {
            near_point(*to, *to2)
                && (knots.first_knot - knots2.first_knot).abs() < SAME
                && (knots.second_last_knot - knots2.second_last_knot).abs() < SAME
                && (knots.first_weight - knots2.first_weight).abs() < SAME
                && (knots.last_weight - knots2.last_weight).abs() < SAME
                && (last_knot - last2).abs() < SAME
                && (degree - degree2).abs() < SAME
                && points.len() == points2.len()
                && points.iter().zip(points2).all(|(p, q)| near_point(p.0, q.0) && (p.1 - q.1).abs() < SAME && (p.2 - q.2).abs() < SAME)
        }
        _ => false,
    }
}

pub(in crate::draw) fn same_rows(a: &[CRow], b: &[CRow]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_row(x, y))
}

/// The row `ix` of a path, written as constants in the shape's own frame as a route is (`rows.rs`). `follow_width` makes the `X` of the last row `Width*1`, as the last row
/// of a file's fixed route is. `None` for a row that is not one of the kinds a carried path holds.
fn emit_row(i: usize, row: &CRow, follow_width: bool, last: usize) -> Option<Arc<Row>> {
    let ix = u32::try_from(i.checked_add(1)?).unwrap_or(u32::MAX);
    let (kind, to) = match row {
        CRow::Move(to) => ("MoveTo", *to),
        CRow::Line(to) => ("LineTo", *to),
        CRow::Arc { to, .. } => ("ArcTo", *to),
        CRow::EllipticalArc { to, .. } => ("EllipticalArcTo", *to),
        CRow::Polyline { to, .. } => ("PolylineTo", *to),
        CRow::Nurbs { to, .. } => ("NURBSTo", *to),
        CRow::Ellipse { .. } | CRow::Cubic { .. } | CRow::Quad { .. } | CRow::SplineStart { .. } | CRow::SplineKnot { .. } => return None,
    };
    let mut out = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
    let x = if follow_width && i == last && i > 0 {
        Cell::with_formula("Width*1", Some(Value::from_text(&number_text(to.x)))).with_unit("IN")
    } else {
        length(to.x)
    };
    put(&mut out, "X", x);
    put(&mut out, "Y", length(to.y));
    match row {
        CRow::Arc { bow, .. } => put(&mut out, "A", plain(*bow).with_unit(BOW_UNIT)),
        CRow::EllipticalArc { mid, angle, ratio, .. } => {
            put(&mut out, "A", length(mid.x));
            put(&mut out, "B", length(mid.y));
            put(&mut out, "C", plain(*angle));
            put(&mut out, "D", plain(*ratio));
        }
        CRow::Polyline { points, .. } => {
            let via: Vec<P> = points.iter().map(|p| (p.x, p.y)).collect();
            put(&mut out, "A", Cell::constant(Value::from_text(&polyline_text(&via))).with_unit("POLYLINE"));
        }
        CRow::Nurbs { knots, last_knot, degree, points, .. } => {
            let mut text = format!("NURBS({},{},1,1", number_text(*last_knot), number_text(*degree));
            for (p, knot, weight) in points {
                text.push_str(&format!(",{},{},{},{}", number_text(p.x), number_text(p.y), number_text(*knot), number_text(*weight)));
            }
            text.push(')');
            put(&mut out, "A", plain(knots.second_last_knot));
            put(&mut out, "B", plain(knots.last_weight));
            put(&mut out, "C", plain(knots.first_knot));
            put(&mut out, "D", plain(knots.first_weight));
            put(&mut out, "E", Cell::constant(Value::from_text(&text)).with_unit("NURBS"));
        }
        CRow::Move(_)
        | CRow::Line(_)
        | CRow::Ellipse { .. }
        | CRow::Cubic { .. }
        | CRow::Quad { .. }
        | CRow::SplineStart { .. }
        | CRow::SplineKnot { .. } => {}
    }
    Some(Arc::new(out))
}

/// The rows of a carried path, numbered from 1.
pub(in crate::draw) fn emit(rows: &[CRow], follow_width: bool) -> Option<Vec<Arc<Row>>> {
    let last = rows.len().saturating_sub(1);
    rows.iter().enumerate().map(|(i, row)| emit_row(i, row, follow_width, last)).collect()
}

pub(in crate::draw) fn finite(rows: &[CRow]) -> bool {
    rows.iter().all(|row| match row {
        CRow::Move(p) | CRow::Line(p) => p.is_finite(),
        CRow::Arc { to, bow } => to.is_finite() && bow.is_finite(),
        CRow::EllipticalArc { to, mid, angle, ratio } => to.is_finite() && mid.is_finite() && angle.is_finite() && ratio.is_finite(),
        CRow::Polyline { to, points } => to.is_finite() && points.iter().all(|p| p.is_finite()),
        CRow::Nurbs { to, points, .. } => to.is_finite() && points.iter().all(|p| p.0.is_finite()),
        CRow::Ellipse { .. } | CRow::Cubic { .. } | CRow::Quad { .. } | CRow::SplineStart { .. } | CRow::SplineKnot { .. } => false,
    })
}

/// The map from the frame a shape had to the frame it has: a point of the old frame, carried to the page by the old pose and back by the new one. A half turn about the
/// pin for a connector whose `Angle` a swap of its ends turned; whatever the poses are, the shape's picture on the page is the same.
pub(in crate::draw) fn transfer(old: &Pose, new: &Pose) -> Affine {
    let at = |p: P| new.down(old.up(p));
    let (origin, x, y) = (at((0.0, 0.0)), at((1.0, 0.0)), at((0.0, 1.0)));
    Affine::new([x.0 - origin.0, x.1 - origin.1, y.0 - origin.0, y.1 - origin.1, origin.0, origin.1])
}

fn inherited_ix(reader: &Reader<'_>, at: &ShapeRef, key: &SectionKey) -> Option<Vec<u32>> {
    let step = reader.resolver().master_step(at).ok().flatten()?;
    let rows = reader.resolver().effective_rows(&SheetRef::Shape(step.shape), key)?;
    Some(rows.iter().filter_map(|row| if let RowKey::Ix(ix) = row.key { Some(ix) } else { None }).collect())
}

/// Whether the cell `X` of the last row holds a formula of its own.
fn last_x_is_formula(rows: &[EffectiveRow<'_>]) -> bool {
    rows.last()
        .and_then(|row| row.cells.iter().find(|(name, _)| name.as_str() == "X"))
        .is_some_and(|(_, found)| found.formula.cell.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_))))
}

/// Whether the `X` and the `Y` of every row are numbers, but for the `X` of the last, which may follow `Width`.
fn in_numbers(rows: &[EffectiveRow<'_>]) -> bool {
    let last = rows.len().saturating_sub(1);
    rows.iter().enumerate().all(|(place, row)| {
        row.cells.iter().all(|(name, found)| {
            let is_formula = found.formula.cell.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)));
            !is_formula || !matches!(name.as_str(), "X" | "Y") || (place == last && name.as_str() == "X")
        })
    })
}

/// The path of the shape at `at`: its `Geometry` sections, read within what the shape and the call may read (`budget` is what the call has left).
pub(in crate::draw) fn read_path(reader: &Reader<'_>, at: &ShapeRef, budget: &mut usize) -> Path {
    let sheet = SheetRef::Shape(at.clone());
    let keys = match reader.resolver().effective_sections_within(&sheet, "Geometry", MAX_SECTIONS) {
        None => return Path::Sections(Vec::new()),
        Some(Err(_)) => return Path::Kept,
        Some(Ok(keys)) => keys,
    };
    let mut sections = Vec::with_capacity(keys.len());
    for key in keys {
        let room = MAX_SHAPE_ROWS.min(*budget);
        let rows = match reader.resolver().effective_rows_within(&sheet, &key, room) {
            None => continue,
            Some(Err(_)) => return Path::Kept,
            Some(Ok(rows)) => rows,
        };
        *budget = budget.saturating_sub(rows.len());
        let (geom, skipped) = diacraft_render::geom_rows(&rows);
        if skipped > 0 || !can_be_carried(&geom) {
            return Path::Kept;
        }
        let inherited = inherited_ix(reader, at, &key);
        sections.push(OldSection { key, rows: geom, inherited, follows_width: last_x_is_formula(&rows), in_numbers: in_numbers(&rows) });
    }
    Path::Sections(sections)
}

/// The sections a path is given when `rows_of` says how the rows of each go, from the rows as they are held and the rows carried by `map` from a shape
/// of `size`. `across` is the width the shape has now, which the `X` of a last row that followed it goes on following when it ends there. A section
/// whose rows come out as they are held is left, with its formulas. `None` when a row cannot be carried.
pub(in crate::draw) fn carried_sections<'s>(
    sections: impl IntoIterator<Item = &'s OldSection>,
    size: P,
    map: Affine,
    across: f64,
    rows_of: impl Fn(Vec<CRow>) -> Option<Vec<CRow>>,
) -> Option<Vec<NewSection>> {
    let mut out = Vec::new();
    for section in sections {
        let stored = carry(&section.rows, size, Affine::IDENTITY);
        let carried = carry(&section.rows, size, map);
        if !finite(&stored) || !finite(&carried) {
            return None;
        }
        let want = rows_of(carried)?;
        if same_rows(&stored, &want) {
            continue;
        }
        let ends_at_width = want.last().and_then(end_of).is_some_and(|last| (last.x - across).abs() < SAME * across.abs().max(1.0));
        out.push(NewSection { ix: section.key.ix, rows: emit(&want, section.follows_width && ends_at_width)?, inherited: section.inherited.clone() });
    }
    Some(out)
}

/// The cells that put the middle of the label of `sheet` at `at`, a point of the shape's frame, each with the number it is to hold: those that hold
/// another. A pin that a formula drives keeps it, and its number goes where [`label::pin_cell`] says, as a reroute writes it.
pub(in crate::draw) fn label_pins(reader: &Reader<'_>, sheet: &SheetRef, at: Point) -> Vec<(CellAddr, f64)> {
    let pins = label::PINS.into_iter().zip([at.x, at.y]);
    pins.filter_map(|((name, creation), want)| Some((label::pin_cell(reader, sheet, name, creation)?, want)))
        .filter(|(addr, want)| want.is_finite() && (reader.addr_number(sheet, addr) - want).abs() > SAME)
        .collect()
}
