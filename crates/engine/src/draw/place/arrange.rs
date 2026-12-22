//! Arrange: rotate, flip, drawing order and align, each an edit of a [`Document`] that a command makes one undo step of (`docs/commands/shapes.md`,
//! **ROTATE-1D-1**, **FLIP-1D-1**).
//!
//! * A turn writes `Angle` (the order of the steps), from just over -180 up to 180 degrees as
//!   files hold it. A flip, which leaves open, mirrors the page picture and never the text.
//! * A one-dimensional shape moves its ends that are not glued (after MOVE-1D), and a plain line also toggles its `FlipY`
//!   A drawn line among them (**FLIP-1D-1**); any other drawn shape has a box.
//! * The drawing order is document order in each `DisplayLevel` band.
//!   An edge to align is the box on the page's, moved as [`crate::draw::move_shapes`] moves (MOVE-1D).

mod order;
mod rect;

pub(in crate::draw) use self::order::restack;

use self::order::bands_of;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, Shape, ShapeList, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome};
use diacraft_sort::SharedSort as _;
use diacraft_units::{Quantity, Unit};

use crate::draw::pen::oned::is_drawn_line_at;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scan::{Named, distinct};
use crate::draw::settle::settle;
use crate::draw::shapes::{ShapesMoved, move_each_held};
use crate::draw::{Problem, checked, page_mut, shape_mut, write_length, write_quantity};

pub(in crate::draw) use rect::Rect;

/// The most a turn may be, in radians: past any angle a person types, short of arithmetic that has lost its digits.
pub(in crate::draw) const MAX_TURN: f64 = 1.0e5;

/// Lengths closer than this are the same place (the cells hold nine places).
pub(crate) const SAME_PLACE: f64 = 1.0e-9;

/// Angles closer than this, in radians, are the same angle, and an angle closer than this to a quarter turn is that quarter turn. One number for
/// both, so that a turn of nothing on an angle that a turn would have snapped writes nothing.
const SAME_ANGLE: f64 = 1.0e-9;

/// `DisplayLevel` -32768: no band.
const RESERVED_BAND: f64 = -32_768.0;

/// How a shape is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turn {
    /// To this angle in radians, each shape about its pin.
    To(f64),
    /// By this angle in radians, counterclockwise: one shape about its pin, several as one about the middle of their joint box.
    By(f64),
}

/// The line a flip mirrors across.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FlipAxis {
    /// Left to right: a mirror across a vertical line (`FlipX`).
    Horizontal,
    /// Top to bottom: a mirror across a horizontal line (`FlipY`).
    Vertical,
}

/// A change of drawing order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stack {
    Front,
    Back,
    Forward,
    Backward,
}

/// An edge or middle to align on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Align {
    Left,
    Center,
    Right,
    Top,
    Middle,
    Bottom,
}

// ---- the shapes a command is about ------------------------------------------------------------------------------------------------

/// A shape an arrange command works on.
pub(in crate::draw) struct Target {
    pub(in crate::draw) id: u32,
    pub(in crate::draw) at: ShapeRef,
    pub(in crate::draw) sheet: SheetRef,
    pub(in crate::draw) one_d: bool,
}

// ---- cells ---------------------------------------------------------------------------------------------------------------------------

/// How a planned write is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::draw) enum Kind {
    Length,
    Angle,
    Flag,
}

/// One cell to write under a shape.
pub(in crate::draw) struct Write {
    pub(in crate::draw) sheet: SheetRef,
    pub(in crate::draw) name: &'static str,
    pub(in crate::draw) kind: Kind,
    pub(in crate::draw) value: f64,
}

// ---- rotate ------------------------------------------------------------------------------------------------------------------------

/// What a turn did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Turned {
    /// How many shapes were turned: a shape whose angle is the angle it is turned to, or whose ends are both glued, is not counted.
    pub count: usize,
    /// The shapes left alone because their `LockRotate` is set, in the order they were named.
    pub locked: Vec<u32>,
}

// ---- flip --------------------------------------------------------------------------------------------------------------------------

/// What [`flip_shapes`] did: how many shapes were flipped, and the shapes their `LockRotate` left alone.
#[derive(Debug, Default)]
pub(crate) struct Flipped {
    pub count: usize,
    pub locked: Vec<crate::draw::protect::Passed>,
}

// ---- align -------------------------------------------------------------------------------------------------------------------------

impl Align {
    /// The distance on the page that takes a box with `r` to the primary's `p` on this edge or middle.
    fn shift(self, p: &Rect, r: &Rect) -> P {
        let (pm, rm) = (p.middle(), r.middle());
        match self {
            Align::Left => (p.x0 - r.x0, 0.0),
            Align::Center => (pm.0 - rm.0, 0.0),
            Align::Right => (p.x1 - r.x1, 0.0),
            Align::Top => (0.0, p.y1 - r.y1),
            Align::Middle => (0.0, pm.1 - rm.1),
            Align::Bottom => (0.0, p.y0 - r.y0),
        }
    }
}

/// The shapes named, each once, in the order they are named (the first of a repeated `ID` counts): every one must be on the page. They are found in one walk of the
/// page, where a search for each walks the page from its top for each, and the first one named that is missing is refused.
pub(in crate::draw) fn targets(doc: &Document, reader: &Reader<'_>, page: u32, ids: &[u32]) -> Result<Vec<Target>, Problem> {
    let ids = distinct(ids);
    let named = Named::of(doc, page, ids.iter().copied())?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let at = named.require(id)?;
        let sheet = SheetRef::Shape(at.clone());
        out.push(Target { id, one_d: reader.is_one_d(&sheet), sheet, at });
    }
    Ok(out)
}

/// Whether `inner` is inside `outer`: a member, or a member of a member, of a group.
fn is_inside(inner: &ShapeRef, outer: &ShapeRef) -> bool {
    inner.path.len() > outer.path.len() && inner.path.starts_with(&outer.path)
}

/// The targets that are not inside another target. A group that is turned, flipped or moved takes its members with it, so a member named with
/// its group would be moved twice: it is left to the group.
pub(in crate::draw) fn outermost(targets: Vec<Target>) -> Vec<Target> {
    let paths: BTreeSet<Vec<u32>> = targets.iter().map(|t| t.at.path.clone()).collect();
    targets.into_iter().filter(|t| !inside_one_of(&t.at, &paths)).collect()
}

/// Whether a shape is inside a shape whose path is in `paths`.
fn inside_one_of(at: &ShapeRef, paths: &BTreeSet<Vec<u32>>) -> bool {
    (1..at.path.len()).any(|k| at.path.get(..k).is_some_and(|prefix| paths.contains(prefix)))
}

/// A turn or a flip is about the page, and a member of a turned or flipped group has its cells in the group's frame: refused for now, as
/// The group frame rule refuses its resize.
pub(in crate::draw) fn refuse_turned_groups(reader: &Reader<'_>, targets: &[Target], verb: &str) -> Result<(), Problem> {
    if targets.iter().any(|t| reader.groups_turn(&t.at)) {
        return Err(Problem::failed(format!("a member of a turned or flipped group cannot be {verb} yet")));
    }
    Ok(())
}

/// Where a shape is on the page, as the points that make its box: its four corners, or for a one-dimensional shape its two ends.
pub(in crate::draw) fn page_points(reader: &Reader<'_>, t: &Target) -> Vec<P> {
    if t.one_d {
        let end = |x: &str, y: &str| reader.parent_to_page(&t.at, (reader.number(&t.sheet, x), reader.number(&t.sheet, y)));
        vec![end("BeginX", "BeginY"), end("EndX", "EndY")]
    } else {
        reader.corners(&t.at).to_vec()
    }
}

/// The joint box of the targets on the page.
pub(in crate::draw) fn joint_box(reader: &Reader<'_>, targets: &[Target]) -> Result<Rect, Problem> {
    Rect::of(targets.iter().flat_map(|t| page_points(reader, t)))
}

/// An angle as a cell holds it: from just over -pi up to pi (the range the files hold), the noise of the arithmetic taken off, and a
/// quarter turn exact, with a whole turn no turn and a zero without a sign.
#[expect(clippy::cast_possible_truncation, reason = "the wrapped angle is from 0 to 2π, so its quarters are 0 to 4 (0 for a non-number)")]
pub(in crate::draw) fn tidy_angle(a: f64) -> f64 {
    let wrapped = a.rem_euclid(TAU);
    let quarters = (wrapped / FRAC_PI_2).round();
    if (wrapped - quarters * FRAC_PI_2).abs() < SAME_ANGLE {
        // A quarter turn, as the exact number of its place in the range (0 to 4 quarters: 4 is a whole turn).
        return match quarters as i64 % 4 {
            1 => FRAC_PI_2,
            2 => PI,
            3 => -FRAC_PI_2,
            _ => 0.0,
        };
    }
    if wrapped > PI { wrapped - TAU } else { wrapped }
}

/// Whether two angles are the same turn, whatever whole turns they differ by.
pub(in crate::draw) fn same_angle(a: f64, b: f64) -> bool {
    let d = (a - b).rem_euclid(TAU);
    d < SAME_ANGLE || TAU - d < SAME_ANGLE
}

/// An angle as the text of a cell: thirteen places, as the files of the application that writes them hold an angle, where a length keeps nine.
pub(crate) fn angle_text(a: f64) -> String {
    let rounded = (a * 1.0e13).round() / 1.0e13;
    Value::from_number(if rounded.is_finite() { rounded + 0.0 } else { 0.0 }).map_or_else(|| "0".to_owned(), |v| v.text().to_owned())
}

/// Whether a formula is `BOUND(...)` or `SETATREF(...)`, which keep themselves and pass a written number on.
fn passes_the_number_on(formula: &str) -> bool {
    let head = formula.trim_start().to_ascii_uppercase();
    head.starts_with("BOUND(") || head.starts_with("SETATREF(")
}

/// Writes `Angle` as a drag does, with all the digits a file holds; a formula that passes the number on gets it by [`write_quantity`], and a
/// guarded cell is an error.
fn write_angle(doc: &mut Document, sheet: &SheetRef, radians: f64) -> Result<(), Problem> {
    write_angle_cell(doc, sheet, "Angle", radians)
}

/// [`write_angle`] for any cell that holds an angle (`TxtAngle`).
pub(in crate::draw) fn write_angle_cell(doc: &mut Document, sheet: &SheetRef, name: &str, radians: f64) -> Result<(), Problem> {
    let addr = CellAddr::direct(name);
    let passes_on = {
        let reader = Reader::new(doc);
        reader
            .resolver()
            .resolve(sheet, &addr)
            .and_then(|found| found.formula.cell)
            .is_some_and(|cell| cell.formula.text().is_some_and(passes_the_number_on))
    };
    if passes_on {
        return write_quantity(doc, sheet, name, &Quantity::new(radians, Unit::Radian));
    }
    match doc.write_cell(sheet, &addr, CellEdit::Value(Value::from_text(&angle_text(radians))), WriteOrigin::Drawing)? {
        WriteOutcome::Written => Ok(()),
        WriteOutcome::KeptGuarded | WriteOutcome::Skipped => {
            Err(Problem::failed(format!("`{name}` is protected by GUARD and cannot be changed by a turn")))
        }
    }
}

pub(in crate::draw) fn apply(doc: &mut Document, writes: Vec<Write>) -> Result<(), Problem> {
    for w in writes {
        match w.kind {
            Kind::Length => write_length(doc, &w.sheet, w.name, checked(w.name, w.value)?)?,
            Kind::Angle => write_angle(doc, &w.sheet, w.value)?,
            Kind::Flag => write_quantity(doc, &w.sheet, w.name, &Quantity::new(w.value, Unit::Unitless))?,
        }
    }
    Ok(())
}

/// Plans the writes that take a pin from `old` to `new` (both in the parent's frame): the coordinates that differ.
fn plan_pin(writes: &mut Vec<Write>, t: &Target, old: P, new: P) {
    for (name, was, now) in [("PinX", old.0, new.0), ("PinY", old.1, new.1)] {
        if (now - was).abs() > SAME_PLACE {
            writes.push(Write { sheet: t.sheet.clone(), name, kind: Kind::Length, value: now });
        }
    }
}

fn plan_angle(writes: &mut Vec<Write>, t: &Target, old: f64, new: f64) {
    let new = tidy_angle(new);
    if !same_angle(new, old) {
        writes.push(Write { sheet: t.sheet.clone(), name: "Angle", kind: Kind::Angle, value: new });
    }
}

/// Which ends of connector `id` are glued: (begin, end).
pub(in crate::draw) fn glued_ends(doc: &Document, page: u32, id: u32) -> (bool, bool) {
    let Some(p) = doc.page(page) else { return (false, false) };
    let has = |cells: [&str; 2]| p.connects.iter().any(|c| c.from_sheet == id && c.from_cell.as_deref().is_some_and(|name| cells.contains(&name)));
    (has(["BeginX", "BeginY"]), has(["EndX", "EndY"]))
}

/// Plans the move of the ends of a one-dimensional shape that are not glued, each carried by `carry` (a page point to a page point).
pub(in crate::draw) fn plan_line(doc: &Document, page: u32, reader: &Reader<'_>, t: &Target, carry: &dyn Fn(P) -> P, writes: &mut Vec<Write>) {
    let (begin_glued, end_glued) = glued_ends(doc, page, t.id);
    for (glued, x_cell, y_cell) in [(begin_glued, "BeginX", "BeginY"), (end_glued, "EndX", "EndY")] {
        if glued {
            continue;
        }
        let old = (reader.number(&t.sheet, x_cell), reader.number(&t.sheet, y_cell));
        let new = reader.point_from_page(&t.at, carry(reader.parent_to_page(&t.at, old)));
        for (name, was, now) in [(x_cell, old.0, new.0), (y_cell, old.1, new.1)] {
            if (now - was).abs() > SAME_PLACE {
                writes.push(Write { sheet: t.sheet.clone(), name, kind: Kind::Length, value: now });
            }
        }
    }
}

/// A point turned counterclockwise by `by` radians about `c`.
fn turn_about(c: P, by: f64, p: P) -> P {
    let (s, k) = by.sin_cos();
    let (x, y) = (p.0 - c.0, p.1 - c.1);
    (c.0 + x * k - y * s, c.1 + x * s + y * k)
}

/// A point mirrored across the vertical line `x = c` (a horizontal flip) or the horizontal line `y = c`.
fn mirror(axis: FlipAxis, c: f64, p: P) -> P {
    match axis {
        FlipAxis::Horizontal => (2.0 * c - p.0, p.1),
        FlipAxis::Vertical => (p.0, 2.0 * c - p.1),
    }
}

/// Turns shapes (**ROTATE-1D-1**). → how many were turned: a shape whose angle is the angle it is turned to, or whose ends are
/// both glued, is not counted, and when none is the document is not touched. A shape whose `LockRotate` is set is left alone
/// ([`turn_shapes`] says which).
pub fn rotate_shapes(doc: &mut Document, page: u32, ids: &[u32], turn: Turn) -> Result<usize, Problem> {
    turn_shapes(doc, page, ids, turn, None).map(|turned| turned.count)
}

/// Turns shapes (**ROTATE-1D-1**). A turn `by` an angle with `about` a page point turns each shape's pin about that point (a shape's own
/// angle goes up by the angle); without `about`, one shape turns about its pin and several as one about the middle of their joint box. **A shape whose `LockRotate` is set
/// is left alone** (it is neither turned nor moved, and its box still counts in the joint box the others turn about), and when every shape named is locked the turn is
/// refused in words. → how many were turned and which were left alone; when none turned, the document is not touched.
pub fn turn_shapes(doc: &mut Document, page: u32, ids: &[u32], turn: Turn, about: Option<P>) -> Result<Turned, Problem> {
    let before = doc.clone();
    let (Turn::To(value) | Turn::By(value)) = turn;
    if !value.is_finite() || value.abs() > MAX_TURN {
        return Err(Problem::bad("the angle must be a number of a few turns at most"));
    }
    if let Some(c) = about {
        if matches!(turn, Turn::To(_)) {
            return Err(Problem::bad("`about` goes with `by`: an `angle` turns each shape about its own pin"));
        }
        checked("about.x", c.0)?;
        checked("about.y", c.1)?;
    }
    // Whole turns are no turn: kept out of the arithmetic, which loses a digit for each decade of them.
    let turn = match turn {
        Turn::To(a) => Turn::To(a.rem_euclid(TAU)),
        Turn::By(d) => Turn::By(d.rem_euclid(TAU)),
    };
    let (writes, count, touched, locked) = {
        let reader = Reader::new(doc);
        let targets = outermost(targets(doc, &reader, page, ids)?);
        refuse_turned_groups(&reader, &targets, "rotated")?;
        let locked: Vec<u32> = targets.iter().filter(|t| reader.number(&t.sheet, "LockRotate") != 0.0).map(|t| t.id).collect();
        if !targets.is_empty() && locked.len() == targets.len() {
            let named: Vec<String> = locked.iter().map(u32::to_string).collect();
            return Err(Problem::failed(format!(
                "{} locked against turning (`LockRotate`): shape {}; clear the lock to turn {}",
                if locked.len() == 1 { "the shape is" } else { "the shapes are" },
                named.join(", "),
                if locked.len() == 1 { "it" } else { "them" }
            )));
        }
        // Where the set turns about: the point asked for, else the middle of the joint box of everything named (a locked shape's box counts, as it is drawn).
        let about_set = match turn {
            Turn::By(_) if about.is_some() => about,
            Turn::By(_) if targets.len() > 1 => Some(joint_box(&reader, &targets)?.middle()),
            _ => None,
        };
        let mut writes = Vec::new();
        let mut count = 0_usize;
        for t in targets.iter().filter(|t| !locked.contains(&t.id)) {
            let planned = writes.len();
            if t.one_d {
                plan_line_turn(doc, page, &reader, t, turn, about_set, &mut writes);
            } else {
                plan_shape_turn(&reader, t, turn, about_set, &mut writes);
            }
            count = count.saturating_add(usize::from(writes.len() > planned));
        }
        (writes, count, targets.iter().filter(|t| !locked.contains(&t.id)).map(|t| t.id).collect::<Vec<u32>>(), locked)
    };
    if writes.is_empty() {
        return Ok(Turned { count: 0, locked });
    }
    apply(doc, writes)?;
    settle(doc, &before, page, &touched, &[])?;
    Ok(Turned { count, locked })
}

/// The writes that turn a two-dimensional shape: its angle, and for a set turned by an angle its pin about the middle of the joint box.
fn plan_shape_turn(reader: &Reader<'_>, t: &Target, turn: Turn, about_set: Option<P>, writes: &mut Vec<Write>) {
    let pose = reader.pose(&t.sheet);
    let wanted = match turn {
        Turn::To(a) => a,
        Turn::By(d) => pose.angle + d,
    };
    plan_angle(writes, t, pose.angle, wanted);
    if let (Turn::By(d), Some(c)) = (turn, about_set) {
        let moved = turn_about(c, d, reader.parent_to_page(&t.at, pose.pin));
        plan_pin(writes, t, pose.pin, reader.point_from_page(&t.at, moved));
    }
}

/// The writes that turn a one-dimensional shape: its free ends. **ROTATE-1D-1**: about the joint box for a set turned `by`; else, with one end glued,
/// about that end, so the line turns by the angle and `angle` is reached exactly; else about the pin.
fn plan_line_turn(doc: &Document, page: u32, reader: &Reader<'_>, t: &Target, turn: Turn, about_set: Option<P>, writes: &mut Vec<Write>) {
    let ends = |x: &str, y: &str| (reader.number(&t.sheet, x), reader.number(&t.sheet, y));
    let (begin, end) = (ends("BeginX", "BeginY"), ends("EndX", "EndY"));
    let pin = reader.parent_to_page(&t.at, ends("PinX", "PinY"));
    let held = match glued_ends(doc, page, t.id) {
        (true, false) => Some(reader.parent_to_page(&t.at, begin)),
        (false, true) => Some(reader.parent_to_page(&t.at, end)),
        _ => None,
    };
    let (by, about) = match turn {
        Turn::By(d) => (d, about_set.or(held).unwrap_or(pin)),
        Turn::To(a) => (a - (end.1 - begin.1).atan2(end.0 - begin.0), held.unwrap_or(pin)),
    };
    plan_line(doc, page, reader, t, &|p| turn_about(about, by, p), writes);
}

/// Flips shapes (**ROTATE-1D-1**, **FLIP-1D-1**). → how many were flipped: a connector with both ends glued is not counted, and when none is the
/// document is not touched. **A shape whose `LockRotate` is set is left alone** (a flip is a turn under the lock, the project
/// rule flipped), as `shape.rotate` leaves it: its box still counts in the joint box the others flip about, and when every shape named is locked the flip is
/// refused in words.
pub(crate) fn flip_shapes(doc: &mut Document, page: u32, ids: &[u32], axis: FlipAxis) -> Result<Flipped, Problem> {
    let before = doc.clone();
    let (writes, count, touched, locked) = {
        let reader = Reader::new(doc);
        let targets = outermost(targets(doc, &reader, page, ids)?);
        refuse_turned_groups(&reader, &targets, "flipped")?;
        let locked: Vec<crate::draw::protect::Passed> = targets
            .iter()
            .filter(|t| crate::draw::protect::is_on(&reader, &t.sheet, crate::draw::protect::Lock::Rotate))
            .map(|t| crate::draw::protect::Passed {
                id: t.id,
                name: crate::draw::protect::name_of(doc, &t.at, t.id),
                why: crate::draw::protect::Why::Own(crate::draw::protect::Lock::Rotate),
            })
            .collect();
        if !targets.is_empty() && locked.len() == targets.len() {
            return Err(crate::draw::protect::refusal(&locked, "flipped"));
        }
        let rect = Rect::of(targets.iter().flat_map(|t| flip_points(&reader, t)))?;
        let c = match axis {
            FlipAxis::Horizontal => (rect.x0 + rect.x1) / 2.0,
            FlipAxis::Vertical => (rect.y0 + rect.y1) / 2.0,
        };
        let mut writes = Vec::new();
        let mut count = 0_usize;
        for t in targets.iter().filter(|t| !locked.iter().any(|l| l.id == t.id)) {
            let planned = writes.len();
            if t.one_d {
                plan_line(doc, page, &reader, t, &|p| mirror(axis, c, p), &mut writes);
                plan_plain_line_flip(doc, page, &reader, t, &mut writes);
            } else {
                plan_shape_flip(&reader, t, axis, c, &mut writes);
            }
            count = count.saturating_add(usize::from(writes.len() > planned));
        }
        let touched = targets.iter().filter(|t| !locked.iter().any(|l| l.id == t.id)).map(|t| t.id).collect::<Vec<u32>>();
        (writes, count, touched, locked)
    };
    if writes.is_empty() {
        return Ok(Flipped { count: 0, locked });
    }
    apply(doc, writes)?;
    settle(doc, &before, page, &touched, &[])?;
    Ok(Flipped { count, locked })
}

/// The points of a target that the box a flip mirrors about is taken from: its [`page_points`], but **a plain line counts by its frame** (**FLIP-1D-1**),
/// so that an arc or a curve is mirrored about the middle of what it covers and not about its chord. The frame of a straight line has its chord along its middle, so nothing changes for one.
fn flip_points(reader: &Reader<'_>, t: &Target) -> Vec<P> {
    if t.one_d && is_drawn_line_at(reader, &t.at) { reader.corners(&t.at).to_vec() } else { page_points(reader, t) }
}

/// The writes that flip a two-dimensional shape: its pin mirrored, its flip toggled, its angle negated.
fn plan_shape_flip(reader: &Reader<'_>, t: &Target, axis: FlipAxis, c: f64, writes: &mut Vec<Write>) {
    let pose = reader.pose(&t.sheet);
    let mirrored = mirror(axis, c, reader.parent_to_page(&t.at, pose.pin));
    plan_pin(writes, t, pose.pin, reader.point_from_page(&t.at, mirrored));
    let (name, flipped) = match axis {
        FlipAxis::Horizontal => ("FlipX", pose.flip_x),
        FlipAxis::Vertical => ("FlipY", pose.flip_y),
    };
    writes.push(Write { sheet: t.sheet.clone(), name, kind: Kind::Flag, value: if flipped { 0.0 } else { 1.0 } });
    plan_angle(writes, t, pose.angle, -pose.angle);
}

/// The write that toggles the `FlipY` of a plain line that is flipped (**FLIP-1D-1**); none for any other shape, for a line both of whose ends are glued, and for a `FlipY` under `GUARD`.
fn plan_plain_line_flip(doc: &Document, page: u32, reader: &Reader<'_>, t: &Target, writes: &mut Vec<Write>) {
    if glued_ends(doc, page, t.id) == (true, true) || !is_drawn_line_at(reader, &t.at) {
        return;
    }
    let found = reader.resolver().resolve(&t.sheet, &CellAddr::direct("FlipY"));
    if found.is_some_and(|f| f.formula.cell.is_some_and(Cell::is_guarded)) {
        return;
    }
    let flipped = reader.pose(&t.sheet).flip_y;
    writes.push(Write { sheet: t.sheet.clone(), name: "FlipY", kind: Kind::Flag, value: if flipped { 0.0 } else { 1.0 } });
}

// ---- drawing order -----------------------------------------------------------------------------------------------------------------

/// Changes the drawing order of shapes. → how many of the shapes named changed place; when none did the document is not touched.
pub(crate) fn order_shapes(doc: &mut Document, page: u32, ids: &[u32], to: Stack) -> Result<usize, Problem> {
    // The positions picked in each list: the page's part (parent path empty) or a group's members.
    let mut lists: BTreeMap<Vec<u32>, BTreeSet<usize>> = BTreeMap::new();
    {
        let reader = Reader::new(doc);
        for t in targets(doc, &reader, page, ids)? {
            if let Some((last, parent)) = t.at.path.split_last() {
                lists.entry(parent.to_vec()).or_default().insert(usize::try_from(*last).unwrap_or(usize::MAX));
            }
        }
    }
    // The deepest lists first: reordering a list changes the places of its members, which are on the way to the lists inside them.
    let mut lists: Vec<(Vec<u32>, BTreeSet<usize>)> = lists.into_iter().collect();
    lists.shared_sort_by_key(|(parent, _)| std::cmp::Reverse(parent.len()));
    let mut moved = 0_usize;
    for (parent, picked) in lists {
        let Some(list) = siblings(doc, page, &parent) else { continue };
        let bands = bands_of(doc, page, &parent, list.len());
        let selected: Vec<bool> = (0..list.len()).map(|i| picked.contains(&i)).collect();
        let new_order = restack(&selected, &bands, to);
        let changed = new_order.iter().enumerate().filter(|(place, was)| selected.get(**was) == Some(&true) && place != *was).count();
        if changed == 0 {
            continue;
        }
        let reordered: ShapeList = new_order.iter().filter_map(|was| list.get(*was).cloned()).collect();
        put_siblings(doc, page, &parent, reordered)?;
        moved = moved.saturating_add(changed);
    }
    Ok(moved)
}

/// The shapes of a list, bottom first: the page's part, or the members of the group at `parent`.
pub(in crate::draw) fn siblings(doc: &Document, page: u32, parent: &[u32]) -> Option<Vec<Arc<Shape>>> {
    if parent.is_empty() {
        doc.page(page).map(|p| p.shapes.iter().cloned().collect())
    } else {
        doc.shape(&ShapeRef { owner: Owner::Page(page), path: parent.to_vec() }).map(|s| s.children.iter().cloned().collect())
    }
}

/// Puts a rebuilt list of shapes in place of the page's, or of a group's members: the one place the drawing order, group and ungroup put a list back. **The unknown nodes among the
/// shapes (a comment, a foreign element) go with the shapes they followed** (`Page::edit_shapes`, `Shape::edit_members`).
pub(in crate::draw) fn put_siblings(doc: &mut Document, page: u32, parent: &[u32], list: ShapeList) -> Result<(), Problem> {
    if parent.is_empty() {
        page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.edit_shapes(|shapes| *shapes = list);
    } else {
        shape_mut(doc, page, parent).ok_or_else(|| Problem::failed("the group went away"))?.edit_members(|members| *members = list);
    }
    Ok(())
}

/// Aligns shapes to the first one named. → how many moved: the first never does, a shape already there does not, and a connector
/// with both ends glued has nothing to move; when none moves the document is not touched. A shape goes no further than its move locks let it, and those the locks held are
/// listed.
pub(crate) fn align_shapes(doc: &mut Document, page: u32, ids: &[u32], how: Align) -> Result<ShapesMoved, Problem> {
    let moves: Vec<(u32, P)> = {
        let reader = Reader::new(doc);
        let targets = targets(doc, &reader, page, ids)?;
        let Some((first, rest)) = targets.split_first() else { return Ok(ShapesMoved::default()) };
        let primary = Rect::of(page_points(&reader, first))?;
        // A shape inside another that is named moves with it, and so does the primary one when it is inside a shape that is named: neither is
        // moved on its own.
        let paths: BTreeSet<Vec<u32>> = targets.iter().map(|t| t.at.path.clone()).collect();
        let mut moves = Vec::with_capacity(rest.len());
        for t in rest.iter().filter(|t| !inside_one_of(&t.at, &paths) && !is_inside(&first.at, &t.at)) {
            let shift = how.shift(&primary, &Rect::of(page_points(&reader, t))?);
            if shift.0.abs() > SAME_PLACE || shift.1.abs() > SAME_PLACE {
                moves.push((t.id, shift));
            }
        }
        moves
    };
    if moves.is_empty() {
        return Ok(ShapesMoved::default());
    }
    move_each_held(doc, page, &moves)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/place/arrange/tests.rs"]
mod tests;
