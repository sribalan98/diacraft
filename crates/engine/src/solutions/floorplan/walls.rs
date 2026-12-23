//! The walls' outlines and Flip Wall on Reference Line.
//!
//! **The band.** A wall is a one-dimensional shape: its frame's x runs along its line from its begin, and its band is the box `0..Width` by
//! `0..Height` of its frame, the line at `LocPinY`. An end of a wall that lies in another wall's band stretches its band (`stretched`). **The
//! outline**: the stretched bands of the page's walls are united (`craft-pathops`, the library of the shape operations), and each wall draws the
//! stretches of the union's outline that lie on its own band; a stretch that lies on two bands is the wall's of the lower `ID`. **An opening**: a
//! door, a window or an opening whose pin lies in the band and whose frame runs along the wall leaves out what the wall draws across its width, and
//! the wall closes its band at the two edges (`gaps`). **What is written** is `write_outline`'s: nothing where the wall already holds what it would
//! be given, so an edit elsewhere on the page writes no wall.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use craft_geom::{FillRule, PathData};
use craft_pathops::try_unite_all_with;
use diacraft_doc::{Cell, CellAddr, CellEdit, CellName, Document, Row, Section, ShapeRef, SheetRef, Value};
use kurbo::{BezPath, PathEl, Point};

use super::Kind;
use super::kinds::on_page;
use crate::draw::{Pose, Problem, Reader, require_shape, shape_mut, write_cells};
use crate::stencil::number_text;

/// The precision handed to the path library, as the shape operations hand it (`shapeops::PRECISION`).
const PRECISION: f64 = 1.0e-5;

/// The most walls one page's outlines are worked out for: past it the page's walls keep what they draw.
pub(crate) const MAX_WALLS: usize = 4_096;

/// The most stretches one wall draws: past it the wall draws its plain band, with no opening cut.
const MAX_PIECES: usize = 2_048;

/// Two lengths this close, in inches of the drawing, are one.
const NEAR: f64 = 1.0e-6;

/// How far past an end a joint may stretch it, in thicknesses of the band it meets.
const MOST_STRETCH: f64 = 2.0;

/// How near parallel a frame must run to a wall to open it: the sine of the angle between them.
const PARALLEL: f64 = 1.0e-4;

/// One wall of the page: where it is, its band and how far each end is stretched.
#[derive(Clone, Debug)]
pub(super) struct Band {
    pub id: u32,
    pub at: ShapeRef,
    pub pose: Pose,
    pub length: f64,
    pub thickness: f64,
    pub line_y: f64,
    /// How far the band reaches past the begin and past the end.
    pub stretch: (f64, f64),
}

type P = (f64, f64);

/// The stretches a wall draws, in its frame: `None` for its plain band.
type Outline = Option<Vec<(P, P)>>;

impl Band {
    /// The band's ends along its frame's x, stretched.
    fn x_range(&self) -> (f64, f64) {
        (-self.stretch.0, self.length + self.stretch.1)
    }

    /// The band's corners on the page, stretched, counterclockwise in its frame.
    fn corners(&self) -> [P; 4] {
        let (x0, x1) = self.x_range();
        [(x0, 0.0), (x1, 0.0), (x1, self.thickness), (x0, self.thickness)].map(|p| self.pose.up(p))
    }

    /// The band's outline on the page, stretched: a closed path of its four corners.
    pub(super) fn path(&self) -> BezPath {
        let mut path = BezPath::new();
        for (i, (x, y)) in self.corners().into_iter().enumerate() {
            if i == 0 {
                path.move_to((x, y));
            } else {
                path.line_to((x, y));
            }
        }
        path.close_path();
        path
    }

    /// The tolerance of a point on the band's edge.
    pub(super) fn slack(&self) -> f64 {
        NEAR.max(self.thickness * 1.0e-3)
    }

    /// Whether a point of the page lies in the band (stretched, or not), its edges included.
    fn holds(&self, p: P, stretched: bool) -> bool {
        let (x, y) = self.pose.down(p);
        let (x0, x1) = if stretched { self.x_range() } else { (0.0, self.length) };
        let e = self.slack();
        x >= x0 - e && x <= x1 + e && y >= -e && y <= self.thickness + e
    }

    /// How far a ray from `p` that goes the page's way `dir` runs in the band before it leaves it (unstretched): 0 for a point outside.
    fn exit(&self, p: P, dir: P) -> f64 {
        let (x, y) = self.pose.down(p);
        let (dx, dy) = self.pose.down_vector(dir);
        let leave = |at: f64, d: f64, low: f64, high: f64| -> f64 {
            if d > NEAR {
                (high - at) / d
            } else if d < -NEAR {
                (low - at) / d
            } else {
                f64::INFINITY
            }
        };
        let t = leave(x, dx, 0.0, self.length).min(leave(y, dy, 0.0, self.thickness));
        if t.is_finite() { t.max(0.0) } else { 0.0 }
    }
}

/// The walls of the top level of `page`, unstretched: a wall with no length, no thickness or a number that is not finite is left out.
pub(super) fn bands(doc: &Document, page: u32, masters: &HashMap<u32, Kind>) -> Vec<Band> {
    let reader = Reader::new(doc);
    let mut out = Vec::new();
    for (at, shape, kind) in on_page(doc, page, masters) {
        if kind != Kind::Wall || out.len() >= MAX_WALLS {
            continue;
        }
        if let Some(band) = band_of(&reader, shape.id, at) {
            out.push(band);
        }
    }
    out
}

/// The band of the wall at `at`.
pub(super) fn band_of(reader: &Reader<'_>, id: u32, at: ShapeRef) -> Option<Band> {
    let sheet = SheetRef::Shape(at.clone());
    let (length, thickness, line_y) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"), reader.number(&sheet, "LocPinY"));
    let pose = reader.pose(&sheet);
    let finite = [length, thickness, line_y, pose.pin.0, pose.pin.1, pose.angle, pose.loc.0, pose.loc.1].iter().all(|v| v.is_finite());
    (finite && length > NEAR && thickness > NEAR).then_some(Band { id, at, pose, length, thickness, line_y, stretch: (0.0, 0.0) })
}

/// Stretches each band's ends that lie in another band (**a joint**): an end of a wall that lies in another wall's band (to a millionth of an inch,
/// or a thousandth of the band's thickness) stretches its band, along its line, to where the line leaves that band, at most [`MOST_STRETCH`] times
/// that band's thickness. At a corner both bands reach the outside corner, and at a T the stem reaches the far side.
pub(super) fn stretched(bands: &mut [Band]) {
    let plain: Vec<Band> = bands.to_vec();
    for band in bands.iter_mut() {
        let ends = [((0.0, band.line_y), (-1.0, 0.0)), ((band.length, band.line_y), (1.0, 0.0))];
        let mut reach = [0.0_f64; 2];
        for (k, (local, way)) in ends.into_iter().enumerate() {
            let (p, dir) = (band.pose.up(local), band.pose.up_vector(way));
            for other in plain.iter().filter(|o| o.id != band.id && o.holds(p, false)) {
                let run = other.exit(p, dir).min(other.thickness * MOST_STRETCH);
                if let Some(r) = reach.get_mut(k) {
                    *r = r.max(run);
                }
            }
        }
        band.stretch = (reach[0], reach[1]);
    }
}

/// The straight stretches of a path's outline, on the page.
fn segments(path: &BezPath) -> Vec<(P, P)> {
    let mut out = Vec::new();
    let (mut start, mut pen) = (Point::ZERO, Point::ZERO);
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                start = p;
                pen = p;
            }
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => {
                out.push(((pen.x, pen.y), (p.x, p.y)));
                pen = p;
            }
            PathEl::ClosePath => {
                if pen.distance(start) > NEAR {
                    out.push(((pen.x, pen.y), (start.x, start.y)));
                }
                pen = start;
            }
        }
    }
    out
}

/// The part of the segment `a`..`b` inside the box `x0..x1` by `y0..y1` (Liang and Barsky), if any.
fn clip((a, b): (P, P), (x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> Option<(P, P)> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    for (p, q) in [(-dx, a.0 - x0), (dx, x1 - a.0), (-dy, a.1 - y0), (dy, y1 - a.1)] {
        if p.abs() <= f64::EPSILON {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                t0 = t0.max(r);
            } else {
                t1 = t1.min(r);
            }
        }
    }
    (t0 < t1).then_some(((a.0 + dx * t0, a.1 + dy * t0), (a.0 + dx * t1, a.1 + dy * t1)))
}

/// The parts of the segment `a`..`b` (in a wall's frame) that are not across the open stretch `lo..hi` of x.
fn outside_gap((a, b): (P, P), (lo, hi): (f64, f64)) -> Vec<(P, P)> {
    let dx = b.0 - a.0;
    if dx.abs() <= NEAR {
        return if a.0 <= lo + NEAR || a.0 >= hi - NEAR { vec![(a, b)] } else { Vec::new() };
    }
    let at = |t: f64| (a.0 + dx * t, a.1 + (b.1 - a.1) * t);
    let (ta, tb) = ((lo - a.0) / dx, (hi - a.0) / dx);
    let (t0, t1) = if ta < tb { (ta, tb) } else { (tb, ta) };
    let mut out = Vec::new();
    if t0 > 0.0 {
        out.push((a, at(t0.min(1.0))));
    }
    if t1 < 1.0 {
        out.push((at(t1.max(0.0)), b));
    }
    out.retain(|(p, q)| (q.0 - p.0).hypot(q.1 - p.1) > NEAR);
    out
}

/// The stretch of a wall's frame that the openings of the page leave open, for each opening in it: from where its frame's x starts to where it ends along the wall.
fn gaps(band: &Band, openings: &[(u32, Pose, f64)]) -> Vec<(f64, f64)> {
    let e = band.slack();
    let (x0, x1) = band.x_range();
    openings
        .iter()
        .filter_map(|(_, pose, width)| {
            let (x, y) = band.pose.down(pose.pin);
            let along = band.pose.down_vector(pose.up_vector((1.0, 0.0)));
            let inside = y >= -e && y <= band.thickness + e && x >= -e && x <= band.length + e;
            let parallel = along.1.abs() <= PARALLEL;
            (inside && parallel && *width > NEAR).then(|| ((x - width / 2.0).max(x0), (x + width / 2.0).min(x1)))
        })
        .filter(|(lo, hi)| hi - lo > NEAR)
        .collect()
}

/// The stretches `pieces` with every opening of `open` taken out of them; `None` as soon as they are more than [`MAX_PIECES`], with no further opening read.
fn cut(mut pieces: Vec<(P, P)>, open: impl IntoIterator<Item = (f64, f64)>) -> Option<Vec<(P, P)>> {
    for gap in open {
        pieces = pieces.into_iter().flat_map(|piece| outside_gap(piece, gap)).collect();
        if pieces.len() > MAX_PIECES {
            return None;
        }
    }
    Some(pieces)
}

/// What the wall `band` draws, in its own frame, or `None` for its plain band (the master's drawing).
fn outline(band: &Band, bands: &[Band], union: &[(P, P)], open: &[(f64, f64)]) -> Outline {
    let e = band.slack();
    let (x0, x1) = band.x_range();
    let mut pieces: Vec<(P, P)> = Vec::new();
    for (a, b) in union {
        let local = (band.pose.down(*a), band.pose.down(*b));
        let Some((p, q)) = clip(local, (x0 - e, x1 + e), (-e, band.thickness + e)) else { continue };
        // The box is widened by the slack to keep the stretches that run along its sides; a stretch that crosses a side is cut there, and what is left of it outside, no
        // longer than the slack, is not the band's.
        if (q.0 - p.0).hypot(q.1 - p.1) <= 2.0 * e {
            continue;
        }
        let middle = band.pose.up(((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0));
        if bands.iter().any(|o| o.id < band.id && o.holds(middle, true)) {
            continue;
        }
        pieces.push((p, q));
        if pieces.len() > MAX_PIECES {
            return None;
        }
    }
    let mut pieces = cut(pieces, open.iter().copied())?;
    for (lo, hi) in open {
        for x in [*lo, *hi] {
            if x > x0 + e && x < x1 - e {
                pieces.push(((x, 0.0), (x, band.thickness)));
                if pieces.len() > MAX_PIECES {
                    return None;
                }
            }
        }
    }
    let drawn: f64 = pieces.iter().map(|(p, q)| (q.0 - p.0).hypot(q.1 - p.1)).sum();
    let plain = band.stretch == (0.0, 0.0) && open.is_empty() && (drawn - 2.0 * (band.length + band.thickness)).abs() <= 4.0 * e;
    (!plain).then_some(pieces)
}

/// A length constant of a row.
fn length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// The section that strokes `pieces` (in the wall's frame), numbered `ix`: a `MoveTo` where a stretch does not start where the last ended.
fn section_of(pieces: &[(P, P)], ix: u32) -> Section {
    let mut section = Section::new("Geometry", Some(ix));
    for (flag, on) in [("NoFill", 1.0), ("NoLine", 0.0), ("NoShow", 0.0), ("NoSnap", 0.0), ("NoQuickDrag", 0.0)] {
        // (A new section: no node of a file stands among its cells.)
        let _ = section.put_cell(&CellName::new(flag), plain(on));
    }
    let mut pen: Option<P> = None;
    let mut n = 0_u32;
    let mut row = |kind: &str, p: P, section: &mut Section| {
        n = n.saturating_add(1);
        let mut row = Row { ix: Some(n), row_type: Some(Arc::from(kind)), ..Row::default() };
        // (A new row: no node of a file stands among its cells.)
        let _ = row.put_cell(&CellName::new("X"), length(p.0));
        let _ = row.put_cell(&CellName::new("Y"), length(p.1));
        section.append_row(Arc::new(row));
    };
    for (p, q) in pieces {
        if pen.is_none_or(|at| (at.0 - p.0).hypot(at.1 - p.1) > NEAR) {
            row("MoveTo", *p, &mut section);
        }
        row("LineTo", *q, &mut section);
        pen = Some(*q);
    }
    section
}

/// The `IX` of the `Geometry` sections the wall's master gives it.
fn inherited(doc: &Document, at: &ShapeRef) -> BTreeSet<u32> {
    let master = doc.shape(at).and_then(|s| s.master).and_then(|m| doc.master(m));
    let Some(top) = master.and_then(|m| m.shapes.get(0)) else { return BTreeSet::new() };
    top.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry" && !s.del).filter_map(|s| s.ix).collect()
}

/// The flag that hides a section, as a constant.
fn no_show(on: bool) -> CellEdit {
    CellEdit::Cell(Cell::constant(Value::from_text(if on { "1" } else { "0" })).with_unit("BOOL"))
}

/// Gives the wall at `at` its outline: `Some` stretches, a section of its own after the master's, which are hidden (`NoShow` 1, their rows and the values the
/// wall holds in them kept); `None`, its plain band: the section of its own goes and the master's are shown again. **The outline is the wall's one `Geometry` section whose `IX`
/// is none of its master's**; a wall that holds none and is plain is not written, nor is one that holds what it would be given.
fn write_outline(doc: &mut Document, page: u32, at: &ShapeRef, pieces: Option<&[(P, P)]>) -> Result<(), Problem> {
    let master = inherited(doc, at);
    let sheet = SheetRef::Shape(at.clone());
    let shape = doc.shape(at).ok_or_else(|| Problem::failed("the wall went away"))?;
    let geometry = || shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry");
    let ours: Vec<&Section> = geometry().filter(|s| s.ix.is_some_and(|ix| !master.contains(&ix))).map(|s| &**s).collect();
    let reader = Reader::new(doc);
    let hidden = master.iter().all(|ix| reader.addr_number(&sheet, &CellAddr::in_section("Geometry", Some(*ix), "NoShow")) != 0.0);
    let flags =
        |on: bool| master.iter().map(|ix| (sheet.clone(), CellAddr::in_section("Geometry", Some(*ix), "NoShow"), no_show(on))).collect::<Vec<_>>();
    let Some(pieces) = pieces else {
        if ours.is_empty() {
            return Ok(());
        }
        write_cells(doc, flags(false))?;
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the wall went away"))?;
        Arc::make_mut(&mut shape.sheet).remove_sections(|s| s.name.as_str() == "Geometry" && s.ix.is_some_and(|ix| !master.contains(&ix)));
        return Ok(());
    };
    let above = geometry().filter_map(|s| s.ix).chain(master.iter().copied()).max().map_or(0, |ix| ix.saturating_add(1));
    let ix = ours.first().and_then(|s| s.ix).unwrap_or(above);
    let wanted = section_of(pieces, ix);
    if hidden && ours.len() == 1 && ours.first().is_some_and(|s| **s == wanted) {
        return Ok(());
    }
    if !hidden {
        write_cells(doc, flags(true))?;
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the wall went away"))?;
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.remove_sections(|s| s.name.as_str() == "Geometry" && s.ix.is_some_and(|ix| !master.contains(&ix)));
    sheet.insert_section(usize::MAX, Arc::new(wanted));
    Ok(())
}

/// Draws the walls of `page` again.
pub(super) fn redraw(doc: &mut Document, page: u32, masters: &HashMap<u32, Kind>) -> Result<(), Problem> {
    let mut bands = bands(doc, page, masters);
    if bands.is_empty() {
        return Ok(());
    }
    crate::tally::draw::walls_worked_out(bands.len());
    stretched(&mut bands);
    let reader = Reader::new(doc);
    let openings: Vec<(u32, Pose, f64)> = on_page(doc, page, masters)
        .into_iter()
        .filter(|(_, _, kind)| *kind == Kind::Opening)
        .map(|(at, shape, _)| {
            let sheet = SheetRef::Shape(at);
            (shape.id, reader.pose(&sheet), reader.number(&sheet, "Width"))
        })
        .collect();
    let paths: Vec<PathData> = bands.iter().map(|band| PathData::from_bezpath(&band.path())).collect();
    let inputs: Vec<(&PathData, FillRule)> = paths.iter().map(|p| (p, FillRule::NonZero)).collect();
    // A union the library refuses leaves the walls as they are drawn: the drawing is not wrong, only not cleaned up.
    let Ok(united) = try_unite_all_with(&inputs, PRECISION) else { return Ok(()) };
    let union = segments(&united.to_bezpath());
    let outlines: Vec<(ShapeRef, Outline)> =
        bands.iter().map(|band| (band.at.clone(), outline(band, &bands, &union, &gaps(band, &openings)))).collect();
    for (at, pieces) in outlines {
        write_outline(doc, page, &at, pieces.as_deref())?;
    }
    Ok(())
}

/// Flip Wall on Reference Line: `LocPinY` becomes `Height` less what it was, as a share of `Height`.
pub(super) fn flip_on_reference_line(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let at = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at);
    let reader = Reader::new(doc);
    if !reader.is_one_d(&sheet) {
        return Err(Problem::bad(format!("shape {id} is not a wall drawn along a line")));
    }
    let (height, line_y) = (reader.number(&sheet, "Height"), reader.number(&sheet, "LocPinY"));
    if !(height.is_finite() && line_y.is_finite()) || height <= NEAR {
        return Err(Problem::failed(format!("wall {id} has no thickness to flip")));
    }
    let share = 1.0 - line_y / height;
    if (share * height - line_y).abs() <= NEAR {
        return Ok(());
    }
    let text = if share.abs() <= f64::EPSILON { "0".to_owned() } else { format!("Height*{}", digits(share)) };
    let cell = Cell::with_formula(&text, Some(Value::from_text(&number_text(share * height)))).with_unit("IN");
    write_cells(doc, vec![(sheet, CellAddr::direct("LocPinY"), CellEdit::Cell(cell))])
}

/// A number written with every digit, so that a formula's constant is what it says (a nine-place cache never recalculates).
pub(super) fn digits(n: f64) -> String {
    let text = format!("{n}");
    if text.contains('e') || text.contains("inf") || text.contains("NaN") { number_text(n) } else { text }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/floorplan/walls/unit_tests.rs"]
mod unit_tests;
