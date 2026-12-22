//! Reverse Ends: the begin and the end of a one-dimensional shape swapped, so that the flow runs the other way, with the drawing kept.
//!
//! The rules are in `docs/commands/connectors.md`, "Reverse Ends": the end cells and the triggers swap, with their formulas; the
//! `Connect` rows swap `FromCell` and `FromPart`; the frame follows by its formulas through one recalculation, so no end is placed and no route made;
//! the `Geometry` rows are carried to the new frame and walked the other way; the label keeps its place on the page. A locked or
//! guarded shape is left alone and listed, and a path it cannot read keeps its rows ([`Reversal::geometry_kept`]). One walk of the page finds the
//! shapes; at most [`MAX_SHAPE_ROWS`] rows of a shape, [`MAX_REVERSE_ROWS`] for the call and [`MAX_SECTIONS`] sections of a shape are read; one batch
//! of writes, one pass over the `Connect` rows and one commit do the rest.

mod phases;
mod rows;

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellName, CellWrite, Connect, Connects, Document, EffectiveRow, FormulaSlot, Row, RowKey, SectionKey, Shape, ShapeRef,
    SheetRef, Value, WriteOrigin,
};
use diacraft_geom::GeomRow;
use kurbo::{Affine, Point};

use self::rows::{end_of, reverse_rows, reversible};
use crate::draw::label;
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::draw::rows::{BOW_UNIT, length, plain, polyline_text, put};
use crate::draw::scan;
use crate::draw::settle::{route_after, settle_kept};
use crate::draw::shapeops::{CRow, NurbsKnots, carry};
use crate::draw::{Problem, page_mut, require_page};
use crate::stencil::number_text;

/// The cells that swap, each with the one it swaps with: the place of the begin and the end (the two coordinates) and the triggers that name the shapes they are glued to.
const PAIRS: [(&str, &str); 3] = [("BeginX", "EndX"), ("BeginY", "EndY"), ("BegTrigger", "EndTrigger")];

/// The most rows of paths a call reads in all, counted before any is merged: past it the path of a shape is kept as it is.
pub(crate) const MAX_REVERSE_ROWS: usize = 200_000;

/// The most rows one section of a shape's path may have to be reversed.
const MAX_SHAPE_ROWS: usize = crate::draw::hand::MAX_ROWS;

/// The most `Geometry` sections a shape may have to have its path reversed.
const MAX_SECTIONS: usize = 16;

/// How far two coordinates, knots or ratios may be and be the same.
const SAME: f64 = 1.0e-9;

/// What a call of [`reverse_ends`] did. The shapes of `reversed` are in document order.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Reversal {
    /// The shapes whose begin and end were swapped.
    pub reversed: Vec<u32>,
    /// The shapes left alone because their `LockBegin` or `LockEnd` is on.
    pub locked: Vec<u32>,
    /// The other shapes left alone, each with the reason, in words.
    pub skipped: Vec<NotReversed>,
    /// Shapes of `reversed` whose path was left as their rows draw it, because it could not be read.
    pub geometry_kept: Vec<u32>,
}

/// A shape the call left as it was, and why (a whole sentence that begins with the shape).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotReversed {
    pub id: u32,
    pub why: String,
}

// ------------------------------------------------------------------ the plan

/// One `Geometry` section of a shape as it was, and what it takes to write it again.
struct OldSection {
    key: SectionKey,
    rows: Vec<GeomRow>,
    /// The `IX` of the rows the shape's master gives the section, so that rows the new path does not use do not stay in the merge.
    inherited: Option<Vec<u32>>,
    /// Whether the last row's `X` was a formula (a file's fixed route has `Width*1` there).
    follows_width: bool,
}

/// The path of a shape as it was, or why it is kept.
enum Path {
    /// The sections of the path, in order.
    Sections(Vec<OldSection>),
    /// Left as it is.
    Kept,
}

/// The label of a shape as it was: where the middle of its text block is in the shape's frame, and its `TxtAngle`.
struct Label {
    pin: P,
    angle: f64,
}

/// A shape to reverse, with what was read of it before anything was written.
struct Plan {
    id: u32,
    at: ShapeRef,
    sheet: SheetRef,
    pose: Pose,
    size: P,
    /// The cells that swap: each name and the cell it is given.
    cells: Vec<(&'static str, Cell)>,
    path: Path,
    label: Option<Label>,
}

/// What a shape comes to before anything is written.
enum Verdict {
    Reverse(Box<Plan>),
    Locked,
    Skip(String),
}

/// The rows a `Geometry` section is given: its `IX`, the rows, and the `IX` of the rows its master gives it.
struct NewSection {
    ix: Option<u32>,
    rows: Vec<Arc<Row>>,
    inherited: Option<Vec<u32>>,
}

/// What the swap writes of one shape after the frame has been worked out again: the rows of each section that its path changes, and the label's cells.
struct Written {
    path: Vec<u32>,
    sections: Vec<NewSection>,
    label: Vec<(SheetRef, CellWrite)>,
    kept: bool,
}

impl Reversal {
    /// Why nothing was reversed, in words: the reason of the one shape named, or the first few of the several.
    pub fn refusal(&self, named: usize) -> String {
        let mut reasons: Vec<String> = self.skipped.iter().map(|k| k.why.clone()).collect();
        reasons.extend(self.locked.iter().map(|id| protected_words(*id)));
        match reasons.as_slice() {
            [only] => only.clone(),
            [] => format!("none of the {named} shapes named has a begin and an end to swap"),
            many => {
                let more = many.len().saturating_sub(3);
                let tail = if more > 0 { format!("; and {more} more") } else { String::new() };
                format!("none of the {named} shapes named could be reversed: {}{tail}", many.iter().take(3).cloned().collect::<Vec<_>>().join("; "))
            }
        }
    }

    /// What the call did, in a sentence or two.
    pub fn says(&self) -> String {
        let mut words = match self.reversed.as_slice() {
            [only] => format!("Reversed shape {only}: its begin and end are swapped, with their glue, and the arrows stay on the ends of the path."),
            many => format!(
                "Reversed {} shapes: their begin and end are swapped, with their glue, and the arrows stay on the ends of the path.",
                many.len()
            ),
        };
        if !self.geometry_kept.is_empty() {
            words.push_str(&format!(
                " The path of shape {} could not be reversed (its rows are of a kind this command does not carry over, or too many), so it is drawn from its new begin as its own rows say.",
                listed(&self.geometry_kept)
            ));
        }
        let left: Vec<u32> = self.locked.iter().copied().chain(self.skipped.iter().map(|k| k.id)).collect();
        if !left.is_empty() {
            let (what, were) = if left.len() == 1 { ("shape", "it was") } else { ("shapes", "they were") };
            words.push_str(&format!(" Left as {were}: {what} {}.", listed(&left)));
        }
        words
    }
}

/// Up to five `ids` as words: `3, 4, 9` and, past five, `3, 4, 9, 12, 13 and 40 more`.
fn listed(ids: &[u32]) -> String {
    let shown: Vec<String> = ids.iter().take(5).map(u32::to_string).collect();
    match ids.len().saturating_sub(5) {
        0 => shown.join(", "),
        more => format!("{} and {more} more", shown.join(", ")),
    }
}

fn protected_words(id: u32) -> String {
    format!("shape {id} has its begin or end protected (LockBegin or LockEnd), so it is left as it is")
}

// ------------------------------------------------------------------ the formulas

/// The cell a reference to `name` names after a swap, if `name` is one of the cells that swap (in any letter case).
fn other_name(name: &str) -> Option<&'static str> {
    PAIRS.iter().find_map(|(a, b)| {
        if name.eq_ignore_ascii_case(a) {
            Some(*b)
        } else if name.eq_ignore_ascii_case(b) {
            Some(*a)
        } else {
            None
        }
    })
}

/// `source` with each reference to the shape's own `BeginX`, `EndX`, `BeginY`, `EndY`, `BegTrigger` or `EndTrigger` (no sheet before it, no index) naming the other one;
/// `None` when it has none, or does not parse (it is then moved as it is). The rest of the text is kept character for character.
fn swapped_refs(source: &str) -> Option<String> {
    let spans = diacraft_formula::reference_spans(source).ok()?;
    let mut out = String::with_capacity(source.len());
    let mut copied = 0_usize;
    for span in &spans {
        let reference = &span.reference;
        let [segment] = reference.path.as_slice() else { continue };
        if !reference.qualifiers.is_empty() || segment.index.is_some() || span.start < copied {
            continue;
        }
        let Some(other) = other_name(&segment.name) else { continue };
        out.push_str(source.get(copied..span.start)?);
        out.push_str(other);
        copied = span.end;
    }
    if copied == 0 {
        return None;
    }
    out.push_str(source.get(copied..)?);
    Some(out)
}

/// The cell `name` of `shape` as a swap moves it: the cell the shape holds, its formula's references to its own ends turned; a formula that is inherited stays with its master and the
/// cell moves as the number it has; a cell the shape does not hold moves as the value it inherits. `None` for a cell with no value anywhere.
fn moved_cell(reader: &Reader<'_>, shape: &Shape, sheet: &SheetRef, name: &str) -> Option<Cell> {
    if let Some(held) = shape.sheet.cells.get(&CellName::new(name)) {
        let mut cell = held.clone();
        match &held.formula {
            FormulaSlot::Local(formula) => {
                if let Some(text) = swapped_refs(&formula.source) {
                    cell.formula = FormulaSlot::Local(Arc::new(diacraft_formula::parse(&text)));
                }
            }
            FormulaSlot::Inherit => cell.formula = FormulaSlot::Absent,
            FormulaSlot::Absent | FormulaSlot::NoFormula => {}
        }
        return cell.value.is_some().then_some(cell);
    }
    let found = reader.resolver().resolve(sheet, &CellAddr::direct(name))?;
    let value = found.value.cell.and_then(|c| c.value.clone())?;
    let unit = found.formula.cell.and_then(|c| c.unit.clone()).or_else(|| found.value.cell.and_then(|c| c.unit.clone()));
    Some(Cell { value: Some(value), unit, ..Cell::default() })
}

/// A clamped spline walked the other way: its control points, weights and knots go in the other order, the knots mirrored on the span they cover. `back` is where the reversed
/// row ends (where the row started); `None` for a spline whose knots are not clamped at its start, since its mirror is not a row the file format writes.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the degree is a whole number from 1 to 25")]
fn reverse_nurbs(back: Point, knots: &NurbsKnots, last_knot: f64, degree: f64, via: &[(Point, f64, f64)]) -> Option<CRow> {
    let whole = degree.round();
    if !(degree.is_finite() && (degree - whole).abs() < SAME && (1.0..=25.0).contains(&whole)) {
        return None;
    }
    // The degree is a whole number from 1 to 25.
    let d = whole as usize;
    let n = via.len().checked_add(2)?;
    if n <= d {
        return None;
    }
    let mut listed: Vec<f64> = Vec::with_capacity(n + 1);
    listed.push(knots.first_knot);
    listed.extend(via.iter().map(|v| v.1));
    listed.push(knots.second_last_knot);
    listed.push(last_knot);
    let mut weights: Vec<f64> = Vec::with_capacity(n);
    weights.push(knots.first_weight);
    weights.extend(via.iter().map(|v| v.2));
    weights.push(knots.last_weight);
    if !listed.iter().chain(&weights).all(|v| v.is_finite()) {
        return None;
    }
    // The knots the curve has: the listed ones, then the last one `degree` times.
    let mut full = listed;
    full.extend(std::iter::repeat_n(last_knot, d));
    let total = full.first()? + last_knot;
    let mirrored: Vec<f64> = full.iter().rev().map(|k| total - k).collect();
    let tolerance = SAME * total.abs().max(1.0);
    let sorted = mirrored.windows(2).all(|w| w[0] <= w[1] + tolerance);
    let clamped = mirrored.get(n..).is_some_and(|tail| tail.iter().all(|k| (k - tail[0]).abs() <= tolerance));
    if !sorted || !clamped {
        return None;
    }
    weights.reverse();
    let points: Vec<(Point, f64, f64)> =
        (1..n - 1).map(|i| Some((via.get(n - 2 - i)?.0, *mirrored.get(i)?, *weights.get(i)?))).collect::<Option<Vec<_>>>()?;
    Some(CRow::Nurbs {
        to: back,
        knots: NurbsKnots {
            second_last_knot: *mirrored.get(n - 1)?,
            last_weight: *weights.get(n - 1)?,
            first_knot: *mirrored.first()?,
            first_weight: *weights.first()?,
        },
        last_knot: *mirrored.get(n)?,
        degree,
        points,
    })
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

fn same_rows(a: &[CRow], b: &[CRow]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_row(x, y))
}

/// The row `ix` of a path, written as constants in the shape's own frame as a route is (`rows.rs`). `follow_width` makes the `X` of the last row `Width*1`, as the last row
/// of a file's fixed route is. `None` for a row that is not one of the kinds a reversed path holds.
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

/// The rows of a reversed path, numbered from 1.
fn emit(rows: &[CRow], follow_width: bool) -> Option<Vec<Arc<Row>>> {
    let last = rows.len().saturating_sub(1);
    rows.iter().enumerate().map(|(i, row)| emit_row(i, row, follow_width, last)).collect()
}

fn finite(rows: &[CRow]) -> bool {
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
/// pin for a connector whose `Angle` the swap turned; whatever the poses are, the shape's picture on the page is the same.
fn transfer(old: &Pose, new: &Pose) -> Affine {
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

/// The path of the shape at `at`: its `Geometry` sections, read within what the shape and the call may read (`budget` is what the call has left).
fn read_path(reader: &Reader<'_>, at: &ShapeRef, budget: &mut usize) -> Path {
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
        if skipped > 0 || !reversible(&geom) {
            return Path::Kept;
        }
        let inherited = inherited_ix(reader, at, &key);
        sections.push(OldSection { key, rows: geom, inherited, follows_width: last_x_is_formula(&rows) });
    }
    Path::Sections(sections)
}

/// Judges the shape `id` at `at`.
fn judge(reader: &Reader<'_>, doc: &Document, id: u32, at: &ShapeRef, budget: &mut usize) -> Verdict {
    let sheet = SheetRef::Shape(at.clone());
    let Some(shape) = doc.shape(at) else { return Verdict::Skip(format!("shape {id} is not there")) };
    if !reader.is_one_d(&sheet) {
        return Verdict::Skip(format!("shape {id} is not a connector or a line: it has no begin and end to swap"));
    }
    if reader.number(&sheet, "LockBegin") != 0.0 || reader.number(&sheet, "LockEnd") != 0.0 {
        return Verdict::Locked;
    }
    let guarded = PAIRS
        .iter()
        .flat_map(|(a, b)| [*a, *b])
        .any(|name| reader.resolver().resolve(&sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.cell.is_some_and(Cell::is_guarded)));
    if guarded {
        return Verdict::Skip(format!("shape {id} has a cell of its begin or end that GUARD protects, so its ends cannot be swapped"));
    }
    let mut cells: Vec<(&'static str, Cell)> = Vec::with_capacity(6);
    for (a, b) in PAIRS {
        let (moved_a, moved_b) = (moved_cell(reader, shape, &sheet, a), moved_cell(reader, shape, &sheet, b));
        match (moved_a, moved_b) {
            (Some(x), Some(y)) => {
                if x != y {
                    cells.push((a, y));
                    cells.push((b, x));
                }
            }
            // A trigger on one end only (a connector made here, glued to the whole of a shape at one end) goes to the other end with the end it names, and the end it left
            // holds 0, as a style gives it. A shape that has none is left as it is; an end with no value cannot move.
            (Some(x), None) if a == "BegTrigger" => {
                cells.push((a, Cell::constant(Value::from_text("0"))));
                cells.push((b, x));
            }
            (None, Some(y)) if a == "BegTrigger" => {
                cells.push((a, y));
                cells.push((b, Cell::constant(Value::from_text("0"))));
            }
            _ if a == "BegTrigger" => {}
            _ => return Verdict::Skip(format!("shape {id} has a begin or end cell that holds no value, so its ends cannot be swapped")),
        }
    }
    let size = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let label = shape
        .text
        .is_some()
        .then(|| Label { pin: (reader.number(&sheet, "TxtPinX"), reader.number(&sheet, "TxtPinY")), angle: reader.number(&sheet, "TxtAngle") });
    Verdict::Reverse(Box::new(Plan {
        id,
        at: at.clone(),
        sheet: sheet.clone(),
        pose: reader.pose(&sheet),
        size,
        cells,
        path: read_path(reader, at, budget),
        label,
    }))
}

// ------------------------------------------------------------------ the writes

/// The sections of the shape's reversed path, or `None` when a row cannot be carried over.
fn reversed_path(plan: &Plan, sections: &[OldSection], map: Affine) -> Option<Vec<NewSection>> {
    let mut out = Vec::new();
    for section in sections {
        let stored = carry(&section.rows, plan.size, Affine::IDENTITY);
        let carried = carry(&section.rows, plan.size, map);
        if !finite(&stored) || !finite(&carried) {
            return None;
        }
        let want = reverse_rows(&carried)?;
        // A path the rows draw the other way already (a straight line) is left as it is, with its formulas.
        if same_rows(&stored, &want) {
            continue;
        }
        let ends_at_width = match want.last().and_then(end_of) {
            Some(last) => (last.x - plan.size.0).abs() < SAME * plan.size.0.abs().max(1.0),
            None => false,
        };
        out.push(NewSection { ix: section.key.ix, rows: emit(&want, section.follows_width && ends_at_width)?, inherited: section.inherited.clone() });
    }
    Some(out)
}

/// The cells that keep the label where it is on the page and the way it lies there, for the frame the shape has now (`new`) and the one it had (`plan.pose`). A pin that a
/// formula drives keeps it, and its number goes where [`label::pin_cell`] says, as a reroute writes it.
fn label_writes(plan: &Plan, label: &Label, map: Affine, new: &Pose, reader: &Reader<'_>) -> Vec<(SheetRef, CellWrite)> {
    let at = map * Point::new(label.pin.0, label.pin.1);
    let flipped = plan.pose.flip_x != plan.pose.flip_y;
    // The text block lies at the shape's angle with `TxtAngle` added, or taken off under one flip.
    let net = if flipped { plan.pose.angle - label.angle } else { plan.pose.angle + label.angle };
    let turn = if flipped { new.angle - net } else { net - new.angle };
    let mut writes = Vec::new();
    let mut put = |addr: CellAddr, want: f64| {
        let edit = CellEdit::Value(Value::from_text(&number_text(want)));
        writes.push((plan.sheet.clone(), CellWrite { addr, edit, origin: WriteOrigin::Drawing }));
    };
    for ((name, creation), want) in label::PINS.into_iter().zip([at.x, at.y]) {
        let Some(addr) = label::pin_cell(reader, &plan.sheet, name, creation) else { continue };
        if want.is_finite() && (reader.addr_number(&plan.sheet, &addr) - want).abs() > SAME {
            put(addr, want);
        }
    }
    let want = label::wrapped(turn);
    // A label laid along its line keeps following it: its formula is turned over with the ends, and not replaced by the angle it shows now.
    let laid = reader
        .resolver()
        .resolve(&plan.sheet, &CellAddr::direct("TxtAngle"))
        .and_then(|found| found.formula.cell)
        .and_then(|cell| cell.formula.text());
    if let Some(formula) = laid.and_then(label::reversed_along_path)
        && want.is_finite()
    {
        let formula = diacraft_formula::parse(&formula).into();
        let edit = CellEdit::Formula { formula, value: Some(Value::from_text(&number_text(want))) };
        writes.push((plan.sheet.clone(), CellWrite { addr: CellAddr::direct("TxtAngle"), edit, origin: WriteOrigin::Drawing }));
    } else if want.is_finite() && label::wrapped(reader.number(&plan.sheet, "TxtAngle") - want).abs() > SAME {
        put(CellAddr::direct("TxtAngle"), want);
    }
    writes
}

/// Reverses the begin and the end of the one-dimensional shapes `ids` of page `page`. Each shape that has a begin and an end, whose `LockBegin` and
/// `LockEnd` are off and no cell of whose ends `GUARD` protects, is reversed; the others are left as they are and said in the answer. All or nothing as an edit: an error leaves
/// the document as it was. A page or a shape that is not there is an error, in words.
pub fn reverse_ends(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Reversal, Problem> {
    require_page(doc, page)?;
    let before = doc.clone();
    let (_, named) = scan::named(&before, page, ids)?;
    let mut out = Reversal::default();
    let mut plans: Vec<Plan> = Vec::new();
    {
        let reader = Reader::new(&before);
        let mut budget = MAX_REVERSE_ROWS;
        for (id, at) in &named {
            match judge(&reader, &before, *id, at, &mut budget) {
                Verdict::Reverse(plan) => plans.push(*plan),
                Verdict::Locked => out.locked.push(*id),
                Verdict::Skip(why) => out.skipped.push(NotReversed { id: *id, why }),
            }
        }
    }
    if plans.is_empty() {
        return Ok(out);
    }
    let reversed: HashSet<u32> = plans.iter().map(|p| p.id).collect();
    // The ends, with their formulas and values, swap in one batch of cell writes.
    let changed = phases::swap_end_cells(doc, page, &plans, &reversed)?;
    // What reads the ends is worked out again, and nothing else is: no end is placed by the engine's rule and no route is made again.
    phases::settle_end_readers(doc, page, changed)?;
    // The frame is what the recalculation made it: the path and the label are carried to it.
    let written = phases::carry_to_frame(doc, &plans);
    // The sections of the paths that were written, whole: the cells that read them (a shape tied to the path by `POINTALONGPATH`) are worked out
    // after the write, and not by the recalculation of the swap, which reads the old one (the same work a leg moved by hand and the jumps are given).
    phases::write_reversed_paths(doc, &before, page, &reversed, &plans, written, &mut out)?;
    Ok(out)
}

/// The `Connect` rows of the shapes in `ids` after a swap: `FromCell` and `FromPart` name the other end, and everything else is kept.
fn swap_connects(doc: &mut Document, page: u32, ids: &HashSet<u32>) -> Result<(), Problem> {
    let p = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    if !p.connects.iter().any(|c| ids.contains(&c.from_sheet)) {
        return Ok(());
    }
    let list: Vec<Connect> = p.connects.iter().map(|c| if ids.contains(&c.from_sheet) { swapped_connect(c) } else { c.clone() }).collect();
    p.connects = Connects::from_vec(list);
    Ok(())
}

fn swapped_connect(c: &Connect) -> Connect {
    let mut out = c.clone();
    if let Some(name) = c.from_cell.as_deref() {
        let other = [("BeginX", "EndX"), ("BeginY", "EndY")].iter().find_map(|(a, b)| {
            if name.eq_ignore_ascii_case(a) {
                Some(*b)
            } else if name.eq_ignore_ascii_case(b) {
                Some(*a)
            } else {
                None
            }
        });
        if let Some(other) = other {
            out.from_cell = Some(Arc::from(other));
        }
    }
    out.from_part = c.from_part.map(swapped_part);
    out
}

/// The `FromPart` of a `Connect` row after a swap: 7 and 8 are the begin's x and y, 10 and 11 the end's, 9 and 12 the begin and the end; any other part is as it was. A swap
/// of a swap is the part it began with.
fn swapped_part(part: u32) -> u32 {
    match part {
        7 => 10,
        10 => 7,
        8 => 11,
        11 => 8,
        9 => 12,
        12 => 9,
        other => other,
    }
}

/// A connector glued to a connection point of a shape that was reversed follows the point where the swap put it (the recalculation has moved its end): it is routed again
/// where it moved, as a connector is when the shape it is glued to moves. Only the connectors glued to a reversed shape are looked at, in one pass over the page's rows.
fn follow_connectors_glued_to_them(doc: &mut Document, before: &Document, page: u32, reversed: &HashSet<u32>, plans: &[Plan]) -> Result<(), Problem> {
    // The rows of plain values that ends are glued to are placed again on the reversed path, so that a glued end stays where it is on the page (the project rule).
    let rows = crate::draw::connector_glue::place_again(doc, before, page, &reversed.iter().copied().collect())?;
    if !rows.is_empty() {
        settle_kept(doc, page, &crate::draw::connector_glue::changes_of(rows))?;
    }
    let followers: BTreeSet<u32> = {
        let Some(p) = doc.page(page) else { return Ok(()) };
        p.connects.iter().filter(|c| reversed.contains(&c.to_sheet) && c.to_sheet != c.from_sheet).map(|c| c.from_sheet).collect()
    };
    if followers.is_empty() {
        return Ok(());
    }
    // A row that names a shape the page does not hold (a file's) is left out by the walk, which finds the others in one pass for the drawing now and the drawing before.
    let wanted: HashSet<u32> = followers.iter().copied().collect();
    let (now, was) = (scan::find_named(doc, page, &wanted)?, scan::find_named(before, page, &wanted)?);
    let moved: Vec<u32> = {
        let (reader, old) = (Reader::new(doc), Reader::new(before));
        let own: HashSet<u32> = plans.iter().map(|p| p.id).collect();
        followers
            .iter()
            .copied()
            .filter(|id| !own.contains(id))
            .filter(|id| {
                let (Some(at), Some(then)) = (now.get(id), was.get(id)) else { return false };
                let (a, b) = (SheetRef::Shape(at.clone()), SheetRef::Shape(then.clone()));
                ["BeginX", "BeginY", "EndX", "EndY"].iter().any(|name| (reader.number(&a, name) - old.number(&b, name)).abs() > 1.0e-7)
            })
            .collect()
    };
    if moved.is_empty() {
        return Ok(());
    }
    route_after(doc, before, page, &[], &moved, &[])
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/reverse/tests.rs"]
mod tests;
