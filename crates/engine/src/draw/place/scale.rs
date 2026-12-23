//! Resizing shapes as one, and a group by its box (`docs/commands/shapes.md`).
//!
//! `shape.resize` with `ids` makes the joint box of the shapes named the box it is given, and **every place is carried by the stretch that takes the
//! old box to the new one** (along each page axis about the old box's corner), so the shapes keep their order and their gaps in proportion. A shape
//! is sized along its own axes by the lengths the stretch gives them and keeps its angle and flips, its pin following as
//! [`crate::draw::shapes::resize_shape`] works it out; a connector carries its free ends, and what is glued is routed again by
//! [`crate::draw::settle::settle`]. A group's members follow by their ties, a member held as numbers is carried by the stretch of the
//! group's frame ([`scale_members`]), and then fits the group to them. A shape the size locks hold is sized along its free axis, or
//! left alone and listed, as a line with a locked end is. The members of a turned or flipped group are refused.

use diacraft_doc::{CellAddr, Document, FormulaSlot, ShapeRef, SheetRef};

use crate::draw::arrange::{Rect, SAME_PLACE, Write, apply, joint_box, outermost, plan_line, refuse_turned_groups, targets};
use crate::draw::group::MAX_GROUP_DEPTH;
use crate::draw::pen::oned::write_planned;
use crate::draw::protect::{self, Lock};
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::draw::settle::settle;
use crate::draw::shapes::evaluate_number;
use crate::draw::{Problem, checked, write_length};

/// A joint box with less than this (drawing units) along an axis has no length to stretch along it.
const MIN_EXTENT: f64 = 1.0e-9;

/// The most members of groups one resize carries by their numbers: a group of more is refused in words and the document is as it was.
pub(crate) const MAX_SCALED_MEMBERS: usize = 20_000;

/// What a resize of several shapes did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scaled {
    /// How many shapes changed: those sized, and the connectors with an end moved.
    pub resized: usize,
    /// The shapes left alone by their locks (both size locks, one with `LockAspect`, either on a connector, or a locked end of a line), in the order they were named. A shape sized along one axis only
    /// because the other is locked is not one of them.
    pub locked: Vec<u32>,
    /// The same shapes with the lock that passed each over, for the words of the answer.
    pub passed: Vec<crate::draw::protect::Passed>,
}

/// What a shape's size locks leave of the stretch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sizing {
    /// Sized along both of its own axes.
    Both,
    /// `LockWidth`: the width is kept and the height is sized.
    KeepsWidth,
    /// `LockHeight`: the height is kept and the width is sized.
    KeepsHeight,
    /// `LockAspect`: sized by one factor on both axes.
    Proportional,
    /// Neither sized nor moved: both locks, one of them with `LockAspect`, or either lock on a one-dimensional shape.
    Alone,
}

/// A shape of the set that is sized: where it is and what it comes to.
struct Sized {
    at: ShapeRef,
    sheet: SheetRef,
    pose: Pose,
    old: (f64, f64),
    new: (f64, f64),
    /// The axes whose size a lock keeps (width, height): the cell is not written, so a formula it holds stays, and what it works out to is read once the others are written.
    kept: (bool, bool),
    /// Where the middle of the box goes, on the page.
    centre: P,
    group: bool,
}

/// The factor that takes a length of `old` to `new`: `None` when `old` is too short to stretch (under a billionth) or either is not a number.
pub(crate) fn factor(old: f64, new: f64) -> Option<f64> {
    (old.is_finite() && new.is_finite() && old.abs() >= MIN_EXTENT).then(|| new / old)
}

/// The factors by which a shape turned by `angle` radians has its width and its height scaled when the page is stretched by `sx` along x and `sy` along y: the lengths the
/// stretch gives the shape's own two axes. With `sx == sy` both are that factor, whatever the angle.
pub(crate) fn size_factors(angle: f64, sx: f64, sy: f64) -> (f64, f64) {
    let (s, c) = angle.sin_cos();
    (((sx * c).powi(2) + (sy * s).powi(2)).sqrt(), ((sx * s).powi(2) + (sy * c).powi(2)).sqrt())
}

/// The place a coordinate `v` goes to when the stretch takes the old low edge `old_low` to `new_low` and scales by `scale` (the map of one page axis).
pub(crate) fn carry(v: f64, old_low: f64, new_low: f64, scale: f64) -> f64 {
    new_low + (v - old_low) * scale
}

/// What the locks of a shape make of a stretch: `width`, `height` and `aspect` are whether `LockWidth`, `LockHeight` and `LockAspect` are on. A one-dimensional shape has no
/// width and height of its own to size apart, so either lock leaves it alone and `LockAspect` is not read.
fn sizing(one_d: bool, width: bool, height: bool, aspect: bool) -> Sizing {
    match (one_d, width, height, aspect) {
        (true, false, false, _) | (false, false, false, false) => Sizing::Both,
        (true, ..) | (false, true, true, _) | (false, true, false, true) | (false, false, true, true) => Sizing::Alone,
        (false, true, false, false) => Sizing::KeepsWidth,
        (false, false, true, false) => Sizing::KeepsHeight,
        (false, false, false, true) => Sizing::Proportional,
    }
}

/// The factors by which a shape's own width and height are scaled, given the lengths `(fx, fy)` the stretch gives its two axes and what its locks leave: a kept axis
/// has the factor 1, and a shape that keeps its proportions has the geometric mean of the two on both.
fn held_factors(sizing: Sizing, (fx, fy): (f64, f64)) -> (f64, f64) {
    match sizing {
        Sizing::KeepsWidth => (1.0, fy),
        Sizing::KeepsHeight => (fx, 1.0),
        Sizing::Proportional => {
            let same = (fx * fy).sqrt();
            (same, same)
        }
        Sizing::Both | Sizing::Alone => (fx, fy),
    }
}

/// What a stretch does to the own width and height of one shape of a set: the factors they are scaled by, for a shape whose size locks are
/// `locks` and which is turned by `angle` radians (`one_d`: a one-dimensional shape), when the page is stretched by `sx` along x and `sy` along y. `None` when its locks leave the
/// shape alone, neither sized nor moved. The rule of [`resize_shapes`], for a window that shows the stretch as the release leaves it. A kept axis has the factor 1 and a shape locked
/// in proportion the geometric mean of the two; the shape's middle goes where the stretch puts it whatever the factors.
pub fn set_factors(one_d: bool, locks: crate::draw::protect::SizeLocks, angle: f64, (sx, sy): (f64, f64)) -> Option<(f64, f64)> {
    match sizing(one_d, locks.width, locks.height, locks.aspect) {
        Sizing::Alone => None,
        how => Some(held_factors(how, size_factors(angle, sx, sy))),
    }
}

/// Whether the locks of a shape leave it alone in any stretch of a set: both size locks, or one with `LockAspect`, or either on a one-dimensional shape.
pub fn left_alone(one_d: bool, locks: crate::draw::protect::SizeLocks) -> bool {
    sizing(one_d, locks.width, locks.height, locks.aspect) == Sizing::Alone
}

/// Makes the joint box of the shapes `ids` the box `to` (`x`, `y`, `width`, `height`, drawing units on the page). → what changed; when nothing
/// does, the document is not touched.
pub fn resize_shapes(doc: &mut Document, page: u32, ids: &[u32], to: (f64, f64, f64, f64)) -> Result<Scaled, Problem> {
    let before = doc.clone();
    let (x, y) = (checked("x", to.0)?, checked("y", to.1)?);
    let (width, height) = (checked("width", to.2)?, checked("height", to.3)?);
    if width <= 0.0 || height <= 0.0 {
        return Err(Problem::bad("`width` and `height` must be more than 0"));
    }
    let to = Rect { x0: x, y0: y, x1: checked("x + width", x + width)?, y1: checked("y + height", y + height)? };
    let mut sized: Vec<Sized> = Vec::new();
    let mut line_writes: Vec<Write> = Vec::new();
    let mut locked: Vec<u32> = Vec::new();
    let mut passed: Vec<crate::draw::protect::Passed> = Vec::new();
    let mut lines = 0_usize;
    let mut touched: Vec<u32> = Vec::new();
    {
        let reader = Reader::new(doc);
        let targets = outermost(targets(doc, &reader, page, ids)?);
        refuse_turned_groups(&reader, &targets, "resized")?;
        // A group's members follow its size: one on a locked layer is not resized through it.
        let named: Vec<u32> = targets.iter().map(|t| t.id).collect();
        crate::draw::layers::refuse_locked_member(doc, page, &named, "resized")?;
        let old = joint_box(&reader, &targets)?;
        let (sx, sy) = (stretch(old.x1 - old.x0, width, "width")?, stretch(old.y1 - old.y0, height, "height")?);
        // A resize to the box the shapes have is no resize.
        let same =
            (sx - 1.0).abs() < 1.0e-12 && (sy - 1.0).abs() < 1.0e-12 && (to.x0 - old.x0).abs() < SAME_PLACE && (to.y0 - old.y0).abs() < SAME_PLACE;
        if same {
            return Ok(Scaled::default());
        }
        let map = |p: P| (carry(p.0, old.x0, to.x0, sx), carry(p.1, old.y0, to.y0, sy));
        for t in &targets {
            let is_on = |lock: &str| reader.number(&t.sheet, lock) != 0.0;
            let how = sizing(t.one_d, is_on("LockWidth"), is_on("LockHeight"), is_on("LockAspect"));
            // A line whose end a lock holds is left alone as well: a stretch would move the end.
            let end_lock = [Lock::Begin, Lock::End].into_iter().find(|lock| t.one_d && protect::is_on(&reader, &t.sheet, *lock));
            if how == Sizing::Alone || end_lock.is_some() {
                locked.push(t.id);
                let locks = crate::draw::protect::SizeLocks { width: is_on("LockWidth"), height: is_on("LockHeight"), aspect: is_on("LockAspect") };
                let why = crate::draw::protect::Why::Own(end_lock.filter(|_| how != Sizing::Alone).unwrap_or_else(|| locks.named()));
                passed.push(crate::draw::protect::Passed { id: t.id, name: crate::draw::protect::name_of(doc, &t.at, t.id), why });
                continue;
            }
            touched.push(t.id);
            if t.one_d {
                let planned = line_writes.len();
                plan_line(doc, page, &reader, t, &map, &mut line_writes);
                lines = lines.saturating_add(usize::from(line_writes.len() > planned));
                continue;
            }
            let pose = reader.pose(&t.sheet);
            let corners = reader.corners(&t.at);
            let (w, h) = (reader.number(&t.sheet, "Width"), reader.number(&t.sheet, "Height"));
            let (fx, fy) = held_factors(how, size_factors(pose.angle, sx, sy));
            let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
            sized.push(Sized {
                at: t.at.clone(),
                sheet: t.sheet.clone(),
                pose,
                old: (w, h),
                new: (checked("width", w * fx)?, checked("height", h * fy)?),
                kept: (how == Sizing::KeepsWidth, how == Sizing::KeepsHeight),
                centre: map(middle),
                group: doc.shape(&t.at).is_some_and(|shape| !shape.children.is_empty()),
            });
        }
        if !targets.is_empty() && locked.len() == targets.len() {
            let by_an_end = passed.iter().any(|p| matches!(p.why, protect::Why::Own(Lock::Begin | Lock::End)));
            return Err(if by_an_end { protect::refusal(&passed, "sized") } else { locked_problem(&locked) });
        }
    }
    write_sizes(doc, &sized)?;
    evaluate_kept_sizes(doc, &mut sized);
    write_pins(doc, &sized)?;
    let member_lines = carry_group_members(doc, &sized)?;
    apply(doc, line_writes)?;
    let count = sized.len().saturating_add(lines);
    if count == 0 {
        return Ok(Scaled { resized: 0, locked, passed });
    }
    settle(doc, &before, page, &touched, &member_lines)?;
    Ok(Scaled { resized: count, locked, passed })
}

/// The sizes first: the local pin of each shape is worked out for its new size, and what a group's members hold as formulas of its size follows.
fn write_sizes(doc: &mut Document, sized: &[Sized]) -> Result<(), Problem> {
    for s in sized {
        for (name, now, was) in [("Width", s.new.0, s.old.0), ("Height", s.new.1, s.old.1)] {
            if (now - was).abs() > SAME_PLACE {
                write_length(doc, &s.sheet, name, now)?;
            }
        }
    }
    Ok(())
}

/// A kept size is not written, so a formula in its cell stays (a group whose height follows its text keeps that formula): what the cell works out to once every size is written
/// is the size the shape has, and its pin and its members go by that.
fn evaluate_kept_sizes(doc: &Document, sized: &mut [Sized]) {
    for s in sized {
        if s.kept.0 {
            s.new.0 = evaluate_number(doc, &s.sheet, "Width").unwrap_or(s.new.0);
        }
        if s.kept.1 {
            s.new.1 = evaluate_number(doc, &s.sheet, "Height").unwrap_or(s.new.1);
        }
    }
}

/// The pins, in one reading of the document: the middle of each box where the map put it, and the pin from the middle by the shape's own turn and flips.
fn write_pins(doc: &mut Document, sized: &[Sized]) -> Result<(), Problem> {
    let mut pins: Vec<(SheetRef, &'static str, f64, f64)> = Vec::new();
    {
        let reader = Reader::new(doc);
        for s in sized {
            let loc = (
                evaluate_number(doc, &s.sheet, "LocPinX").unwrap_or_else(|| reader.number(&s.sheet, "LocPinX")),
                evaluate_number(doc, &s.sheet, "LocPinY").unwrap_or_else(|| reader.number(&s.sheet, "LocPinY")),
            );
            let middle = reader.point_from_page(&s.at, s.centre);
            let by = s.pose.up_vector((loc.0 - s.new.0 / 2.0, loc.1 - s.new.1 / 2.0));
            pins.push((s.sheet.clone(), "PinX", middle.0 + by.0, s.pose.pin.0));
            pins.push((s.sheet.clone(), "PinY", middle.1 + by.1, s.pose.pin.1));
        }
    }
    for (sheet, name, value, held) in pins {
        if (value - held).abs() > SAME_PLACE {
            write_length(doc, &sheet, name, checked(name, value)?)?;
        }
    }
    Ok(())
}

/// A group's members that hold their place and size as numbers go with the group's frame, and the lines among them are routed again.
fn carry_group_members(doc: &mut Document, sized: &[Sized]) -> Result<Vec<u32>, Problem> {
    let mut left = MAX_SCALED_MEMBERS;
    let mut member_lines: Vec<u32> = Vec::new();
    for s in sized.iter().filter(|s| s.group) {
        scale_members_of(doc, &s.at, s.old, s.new, &mut left, &mut member_lines)?;
    }
    Ok(member_lines)
}

/// The words that refuse a resize of shapes that are all locked against sizing.
fn locked_problem(locked: &[u32]) -> Problem {
    let named: Vec<String> = locked.iter().map(u32::to_string).collect();
    Problem::failed(format!(
        "{} locked against sizing (`LockWidth` with `LockHeight`, or either with `LockAspect`, or either on a connector): shape {}; clear a lock to size {}",
        if locked.len() == 1 { "the shape is" } else { "the shapes are" },
        named.join(", "),
        if locked.len() == 1 { "it" } else { "them" }
    ))
}

/// The factor of one page axis: the new length over the old, or the words that say the shapes have none along it.
fn stretch(old: f64, new: f64, what: &str) -> Result<f64, Problem> {
    factor(old, new).ok_or_else(|| Problem::failed(format!("the shapes' joint box has no {what} to stretch: it is a line along the other axis")))
}

/// Carries the members of the group at `group`, whose size goes from `old` to `new` (`Width`, `Height`), by the stretch of its own frame, within
/// `left` members for the whole command. A group with no size along an axis has nothing to stretch along it.
pub(in crate::draw) fn scale_members_of(
    doc: &mut Document,
    group: &ShapeRef,
    old: (f64, f64),
    new: (f64, f64),
    left: &mut usize,
    lines: &mut Vec<u32>,
) -> Result<(), Problem> {
    match (factor(old.0, new.0), factor(old.1, new.1)) {
        (Some(sx), Some(sy)) => scale_members(doc, group, (sx, sy), left, lines, 0),
        _ => Ok(()),
    }
}

/// Writes the numbers the members of `group` hold, stretched by (`sx`, `sy`): a member's `PinX`, `PinY`, `Width`, `Height`, a local
/// pin held as a number and the ends of a line, while a cell that holds a tie follows by its formula and one that holds any other formula is data and
/// is left as it is. Members that are groups are carried by the factors their own size comes to, once the numbers of this level are written (a tie to
/// this group follows its new size).
fn scale_members(
    doc: &mut Document,
    group: &ShapeRef,
    (sx, sy): (f64, f64),
    left: &mut usize,
    lines: &mut Vec<u32>,
    depth: usize,
) -> Result<(), Problem> {
    if depth > MAX_GROUP_DEPTH {
        return Err(Problem::failed("a group inside this many groups is not resized"));
    }
    let mut writes: Vec<(SheetRef, &'static str, f64)> = Vec::new();
    let mut inner: Vec<(ShapeRef, (f64, f64))> = Vec::new();
    {
        let reader = Reader::new(doc);
        let Some(shape) = doc.shape(group) else { return Ok(()) };
        for (index, child) in shape.children.iter().enumerate() {
            if child.del {
                continue;
            }
            *left = left
                .checked_sub(1)
                .ok_or_else(|| Problem::failed(format!("a group of more than {MAX_SCALED_MEMBERS} members is not resized in one step")))?;
            let Ok(step) = u32::try_from(index) else { continue };
            let mut path = group.path.clone();
            path.push(step);
            let at = ShapeRef { owner: group.owner, path };
            let sheet = SheetRef::Shape(at.clone());
            // The number a cell holds when it holds no formula of its own: a formula is data, and a tie to the group follows the group.
            let constant = |name: &str| -> Option<f64> {
                let found = reader.resolver().resolve(&sheet, &CellAddr::direct(name))?;
                if found.formula.cell.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_))) {
                    return None;
                }
                found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).filter(|n| n.is_finite())
            };
            let factors: [(&'static str, f64); 6] = if reader.is_one_d(&sheet) {
                // A line carried by the stretch has its route made again with the rest of the edit.
                lines.push(child.id);
                [("BeginX", sx), ("BeginY", sy), ("EndX", sx), ("EndY", sy), ("PinX", sx), ("PinY", sy)]
            } else {
                let (lx, ly) = size_factors(reader.number(&sheet, "Angle"), sx, sy);
                [("PinX", sx), ("PinY", sy), ("Width", lx), ("Height", ly), ("LocPinX", lx), ("LocPinY", ly)]
            };
            for (name, by) in factors {
                if let Some(value) = constant(name) {
                    writes.push((sheet.clone(), name, value * by));
                }
            }
            if !child.children.is_empty() && !reader.is_one_d(&sheet) {
                inner.push((at, (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"))));
            }
        }
    }
    write_planned(doc, writes)?;
    for (at, (w, h)) in inner {
        let sheet = SheetRef::Shape(at.clone());
        let (w2, h2) = (evaluate_number(doc, &sheet, "Width").unwrap_or(w), evaluate_number(doc, &sheet, "Height").unwrap_or(h));
        if let (Some(fx), Some(fy)) = (factor(w, w2), factor(h, h2)) {
            scale_members(doc, &at, (fx, fy), left, lines, depth + 1)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/place/scale/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/place/scale/kani_proofs.rs"]
mod kani_proofs;
