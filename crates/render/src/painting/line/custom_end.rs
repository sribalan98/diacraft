//! A line end drawn from a master (DD18).
//!
//! A `BeginArrow` or `EndArrow` of 254 whose formula is `USE("<name>")` names a master that is a line end by its `PatternFlags` (bit 2):
//! one shape or one group, drawn pointing right with its pin on the line's end point. Its sections are drawn as
//! a shape's own are, in the line's colour and transparency, an outline one line weight wide; its text, gradient fills and line ends are not
//! drawn, and a `USE` among them is not followed. Its size, its turn and where it cuts the shaft follow
//! (`ends::box_share` and `ends::plan`). DiaCraft's own line ends are drawn by their own rows ([`END_ROW`], [`END_PAINT_ROW`]). A master past a
//! cap (`survey`), one that is no line end, one with no geometry and one the line's sizes cannot draw are number 4 with the note
//! ([`Refusal`]).

mod form;
mod survey;

pub(crate) use form::{Form, Sizing};
pub(crate) use survey::Survey;

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Master, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_formula::Expr;
use diacraft_geom::{combined_fill, finite_or_zero, kurbo::Size};
use kurbo::{Affine, BezPath};

use crate::cells::geometry;
use crate::cells::read::{Cx, sheet_of};
use crate::cells::style::{FillLook, Looks};
use crate::frames::frame::local_transform;
use crate::frames::limits::{MAX_END_DEPTH, MAX_END_ROWS, MAX_END_SECTIONS, MAX_END_SHAPES};
use crate::painting::line::ends::{Course, EndPart, classify, subpaths};

/// The `PatternFlags` bit that makes a master a line end.
const IS_END: u32 = 2;
/// The bit that keeps the end upright (`0x100`).
const UPRIGHT: u32 = 256;
/// The bit that makes the end scaled (`0x400`).
const SCALED: u32 = 1024;

/// The name of the `User` row of the top shape of a line-end master of DiaCraft's own (the 30 designs of `diacraft_engine::line_styles`):
/// its `Value` is the design's id. Each shape of such a master is drawn with its own width: its outline is as wide as its `LineWeight`, a
/// length of the master scaled with the drawing. A program that knows no such rows draws the whole figure in the line's colour at the
/// line's weight.
pub const END_ROW: &str = "DiaCraftLineEnd";
/// The name of the `User` row of a shape of such a master that keeps its own fill and line colours, under the line's transparency; every
/// other shape takes the line's colour, as any custom end does.
pub const END_PAINT_ROW: &str = "DiaCraftEndPaint";
/// What [`END_PAINT_ROW`] holds for a shape that keeps its own colours.
pub const END_PAINT_OWN: &str = "own";

/// A line end's caps.
pub(crate) const END_CAPS: Caps =
    Caps { sections: MAX_END_SECTIONS, rows: MAX_END_ROWS, shapes: MAX_END_SHAPES, depth: MAX_END_DEPTH, one_top: true };

/// Why a master is not drawn as a line end: every one of them is number 4 with the note, except [`Refusal::Budget`], which draws nothing (the frame's work budget said no).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The cell names no master, or the master's `PatternFlags` lack 2.
    NotAnEnd,
    /// The master holds no top shape, more than one (a pattern is one shape or one group) or nothing that paints.
    NoGeometry,
    /// More sections, rows, shapes or levels than the caps, or a line of more pieces than copies of the end are drawn on.
    PastCaps,
    /// The master's box has no height, or the scale the line's weight asks for is no number a drawing can hold.
    Unusable,
    /// The frame's work budget has no room for the master's rows.
    Budget,
}

/// The caps a master drawn as a pattern is counted against before anything of it is built: a line end's or a fill or line pattern's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Caps {
    pub sections: usize,
    pub rows: usize,
    pub shapes: usize,
    pub depth: usize,
    /// Whether the master must hold exactly one top shape (a line end is one shape or one group); a pattern's tile may hold several.
    pub one_top: bool,
}

/// What a master holds, counted against [`Caps`] before it is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Count {
    /// Shapes of the master, a group's members counted.
    pub shapes: usize,
    /// Rows of geometry over all of them.
    pub rows: usize,
}

impl Caps {
    /// The most rows a build of a master within the caps counts: its rows, and one for each section it lists (`geometry::build`).
    pub(crate) const fn built_rows(&self) -> usize {
        self.rows.saturating_add(self.sections)
    }
}

/// The name a cell's `USE` holds, when its formula is one (`USE("Name")` or `USE({GUID})`): found through inheritance, so a connector that inherits the end from its master has it.
pub(crate) fn used_name(cx: &Cx<'_, '_>, at: &SheetRef, cell: &str) -> Option<Arc<str>> {
    let found = cx.res.resolve(at, &CellAddr::direct(cell))?;
    let FormulaSlot::Local(formula) = &found.formula.cell?.formula else { return None };
    match formula.ast.as_ref().ok()? {
        Expr::Call(call) if call.is("USE") => match call.args.first() {
            Some(Some(Expr::Str(name) | Expr::Guid(name))) => Some(Arc::clone(name)),
            _ => None,
        },
        _ => None,
    }
}

/// The master a `USE` name finds: the first master of the document whose `NameU` or `UniqueID` is the name, as `calc` finds a master by name.
pub(crate) fn master_named<'d>(doc: &'d Document, name: &str) -> Option<&'d Master> {
    doc.masters.iter().find(|m| m.name_u.as_deref() == Some(name) || m.unique_id.as_deref() == Some(name)).map(|m| &**m)
}

/// Counts what `master` holds against `caps`: `Err(PastCaps)` past one, `Err(NoGeometry)` for a master with no top shape (or not exactly one where `caps` asks for one) or no section in any
/// shape. A look at each layer of each shape, not at each row, so a master of a million rows costs what a master of ten does; nothing is built. **The one count** a line end and a pattern share.
pub(crate) fn count(cx: &Cx<'_, '_>, master: &Master, caps: &Caps) -> Result<Count, Refusal> {
    let owner = Owner::Master(master.id);
    let tops = cx.res.shapes(owner).map_or(0, |tops| tops.len());
    if tops == 0 || (caps.one_top && tops != 1) {
        return Err(Refusal::NoGeometry);
    }
    // The tops are held to the cap of shapes before any is listed.
    if tops > caps.shapes {
        return Err(Refusal::PastCaps);
    }
    let (mut shapes, mut sections, mut rows) = (0usize, 0usize, 0usize);
    let mut stack: Vec<(ShapeRef, usize)> =
        (0..tops).rev().filter_map(|i| u32::try_from(i).ok()).map(|i| (ShapeRef::top(owner, i), 0usize)).collect();
    while let Some((at, depth)) = stack.pop() {
        let Some(shape) = cx.res.shape(&at) else { return Err(Refusal::NoGeometry) };
        if shape.del {
            continue;
        }
        shapes = shapes.saturating_add(1);
        // The shapes counted, and the ones waiting, are held to the cap before any member is listed: a group of a million members is refused at once.
        let pending = shapes.saturating_add(stack.len()).saturating_add(shape.children.len());
        if depth >= caps.depth || pending > caps.shapes {
            return Err(Refusal::PastCaps);
        }
        let sheet = sheet_of(&at);
        match cx.res.effective_sections_within(&sheet, "Geometry", caps.sections.saturating_sub(sections)) {
            Some(Ok(keys)) => {
                sections = sections.saturating_add(keys.len());
                for key in &keys {
                    rows = rows.saturating_add(cx.res.rows_held(&sheet, key).unwrap_or(0));
                    if rows > caps.rows {
                        return Err(Refusal::PastCaps);
                    }
                }
            }
            Some(Err(_)) => return Err(Refusal::PastCaps),
            None => {}
        }
        for i in (0..shape.children.len()).rev() {
            if let Ok(i) = u32::try_from(i) {
                stack.push((at.child(i), depth + 1));
            }
        }
    }
    // A master with no section in any shape has nothing to draw, and is refused before any work is charged.
    if sections == 0 {
        return Err(Refusal::NoGeometry);
    }
    Ok(Count { shapes, rows })
}

/// Counts what `master` holds, and refuses it when it is no line end or is past a cap, by [`count`] with [`END_CAPS`].
/// The frame charges the counted rows as work before the master is built, so a page of lines that name one master is counted.
pub(crate) fn survey(cx: &Cx<'_, '_>, master: &Master) -> Result<Survey, Refusal> {
    let flags = master.pattern_flags.unwrap_or(0);
    if flags & IS_END == 0 {
        return Err(Refusal::NotAnEnd);
    }
    let Count { shapes, rows } = count(cx, master, &END_CAPS)?;
    Ok(Survey { shapes, rows, flags, master: master.id })
}

/// How many copies of an end a line of this `path` takes at each of its ends: one for every open piece of it, which is what `ends::plan` puts a mark on.
pub(crate) fn copies_on(path: &BezPath) -> usize {
    subpaths(path).iter().filter(|piece| matches!(classify(piece), Course::Open(_))).count()
}

/// The text of the `Value` of the `User` row `name` of the shape at `at`.
fn user_text(cx: &Cx<'_, '_>, at: &SheetRef, name: &str) -> Option<Arc<str>> {
    cx.text_at(at, &CellAddr::in_row("User", None, RowKey::name(name), "Value"))
}

/// Builds the master `survey` counted: the sections of each shape as a shape draws them, moved to the pin of the master's top shape. `rows_left` is what the frame may still build. The caps the
/// survey held the rows to hold them again by the paths they make.
pub(crate) fn build(cx: &Cx<'_, '_>, survey: &Survey, rows_left: usize) -> Result<Form, Refusal> {
    let rows_left = rows_left.min(END_CAPS.built_rows());
    let owner = Owner::Master(survey.master);
    let who = || "a line end's master".to_owned();
    let (mut fill, mut stroke) = (BezPath::new(), BezPath::new());
    let mut parts: Vec<EndPart> = Vec::new();
    let (mut rows, mut box_height) = (0usize, 0.0);
    let styled = user_text(cx, &sheet_of(&ShapeRef::top(owner, 0)), END_ROW).is_some_and(|id| !id.is_empty());
    // The top shape's frame to the pin: the shape's own transform without the move to its pin (the pin is the origin).
    let mut stack = vec![(ShapeRef::top(owner, 0), Affine::IDENTITY, 0usize)];
    while let Some((at, parent, depth)) = stack.pop() {
        let Some(shape) = cx.res.shape(&at) else { continue };
        if shape.del || depth >= MAX_END_DEPTH {
            continue;
        }
        let sheet = sheet_of(&at);
        let local = local_transform(cx, &sheet);
        let affine = if depth == 0 {
            box_height = finite_or_zero(cx.num(&sheet, "Height"));
            Affine::translate((-finite_or_zero(cx.num(&sheet, "PinX")), -finite_or_zero(cx.num(&sheet, "PinY")))) * local
        } else {
            parent * local
        };
        let size = Size::new(finite_or_zero(cx.num(&sheet, "Width")), finite_or_zero(cx.num(&sheet, "Height")));
        let Some(geom) = geometry::build(cx, &sheet, size, rows_left.saturating_sub(rows), &who) else { return Err(Refusal::PastCaps) };
        rows = rows.saturating_add(geom.rows);
        // The shape's own look says whether it fills and whether it outlines (a fill pattern or a line pattern of 0 paints none of its sections).
        let no_fill = matches!(Looks::fill(cx, &sheet, None, &who), FillLook::None);
        let outlined = Looks::line(cx, &sheet, None, &who).is_some();
        let filled = combined_fill(geom.sections.iter().filter(|s| s.flags.paint(no_fill).fill).map(|s| (&s.fill, s.flags)));
        let mut outline = BezPath::new();
        if outlined {
            for section in geom.sections.iter().filter(|s| s.flags.paint(false).stroke) {
                outline.extend((affine * section.stroke.clone()).elements().iter().copied());
            }
        }
        if styled {
            let own = user_text(cx, &sheet, END_PAINT_ROW).is_some_and(|word| &*word == END_PAINT_OWN);
            let colour = |name: &str| own.then(|| cx.colour(&sheet, name)).flatten();
            let part = EndPart {
                fill: affine * filled,
                stroke: outline,
                fill_color: colour("FillForegnd"),
                stroke_color: colour("LineColor"),
                width: finite_or_zero(cx.num(&sheet, "LineWeight")).max(0.0),
                cap: finite_or_zero(cx.num(&sheet, "LineCap")).clamp(0.0, 2.0) as u8,
            };
            if !(part.fill.is_empty() && part.stroke.is_empty()) {
                parts.push(part);
            }
        } else {
            fill.extend((affine * filled).elements().iter().copied());
            stroke.extend(outline.elements().iter().copied());
        }
        for i in (0..shape.children.len()).rev() {
            if let Ok(i) = u32::try_from(i) {
                stack.push((at.child(i), affine, depth + 1));
            }
        }
    }
    if fill.is_empty() && stroke.is_empty() && parts.is_empty() {
        return Err(Refusal::NoGeometry);
    }
    if !(fill.is_finite() && stroke.is_finite() && parts.iter().all(|p| p.fill.is_finite() && p.stroke.is_finite())) {
        return Err(Refusal::Unusable);
    }
    Ok(Form { fill, stroke, parts, box_height, upright: survey.flags & UPRIGHT != 0, scaled: survey.flags & SCALED != 0, rows })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/line/custom_end/tests.rs"]
mod tests;
