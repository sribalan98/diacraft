//! Taking shapes from one frame to another while they keep where they draw: group, ungroup, and a copy of a member of a group
//! (a shape's cells are in the frame of its parent). Its pose is carried by the map from the old parent's frame to
//! the new, an [`Affine`]: a turn, perhaps a mirror, and a move. The rule is in `docs/commands/shapes.md`, "Group and Ungroup".
//!
//! A glued end of a one-dimensional shape is carried by its cached value, under the `Evaluation` origin, so its formula stays and is worked out again
//! where `calc` can; an end glued by a function `calc` cannot work out (`_WALKGLUE`) is then where the file had it, and the engine's own placement
//! rule is not asked. A map that mirrors is refused for a one-dimensional shape: its `Begin` and `End` ends are fixed by its frame,
//! which a mirror would turn about, and no source says what a viewer would then draw. One that lies along the axes of its parent keeps its `Angle`,
//! and what it holds as numbers is carried (`along.rs`).

mod along;

use std::collections::HashSet;

use diacraft_doc::{CachedUnit, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, ShapeRef, Sheet, SheetRef, Value, WriteOrigin};

use self::along::Along;
use crate::draw::Problem;
use crate::draw::arrange::{Kind, SAME_PLACE, Write, apply, same_angle, tidy_angle};
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::stencil::number_text;

/// The most rows of paths one carry reads, of the shapes sized by their ends: past it a path is left as its rows are.
const MAX_CARRIED_ROWS: usize = 200_000;

/// The cells that say where a shape is in its frame: what a formula that carries a point between frames reads of it.
pub(crate) const POSE_CELLS: [&str; 7] = ["PinX", "PinY", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"];

/// A map of the plane that a turn, a mirror and a move make: `p` goes to `R(angle) F p + t`, where `F` negates x for `flip_x` and y for `flip_y`
/// first (the order). A map that negates both is a half turn, and is held as one: at most one flip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Affine {
    angle: f64,
    flip_x: bool,
    flip_y: bool,
    t: P,
}

/// A shape to carry to a new parent.
pub(crate) struct Lift {
    pub id: u32,
    pub at: ShapeRef,
    /// The map from the frame the shape's cells are in to the one they are to be in.
    pub by: Affine,
}

/// What carrying shapes writes: cells as a drag writes them, and the cached values of glued ends.
struct Plan {
    writes: Vec<Write>,
    /// The cached value of a glued end cell, carried: the cell's shape, its name and the number.
    cached: Vec<(SheetRef, &'static str, f64)>,
    /// The shapes sized by their ends, as they are before the ends are carried through a turn.
    along: Vec<Along>,
    /// How many rows of their paths may still be read.
    rows: usize,
}

impl Affine {
    /// A move by (`dx`, `dy`).
    pub(crate) fn translation(dx: f64, dy: f64) -> Affine {
        Affine { angle: 0.0, flip_x: false, flip_y: false, t: (dx, dy) }
    }

    /// The map from a shape's frame to its parent's.
    pub(crate) fn of_pose(pose: &Pose) -> Affine {
        Affine { angle: pose.angle, flip_x: pose.flip_x, flip_y: pose.flip_y, t: pose.up((0.0, 0.0)) }.normal()
    }

    fn normal(mut self) -> Affine {
        if self.flip_x && self.flip_y {
            self.angle += std::f64::consts::PI;
            self.flip_x = false;
            self.flip_y = false;
        }
        self
    }

    /// The parts of the map, for a copy that carries it to another drawing: the angle, the flips, and the move.
    pub(crate) fn parts(&self) -> (f64, bool, bool, P) {
        (self.angle, self.flip_x, self.flip_y, self.t)
    }

    /// The map whose parts are these ([`Affine::parts`]).
    pub(crate) fn from_parts(angle: f64, flip_x: bool, flip_y: bool, t: P) -> Affine {
        Affine { angle, flip_x, flip_y, t }.normal()
    }

    /// Where a point goes.
    pub(crate) fn apply(&self, p: P) -> P {
        Pose { pin: self.t, loc: (0.0, 0.0), angle: self.angle, flip_x: self.flip_x, flip_y: self.flip_y }.up(p)
    }

    /// Whether the map mirrors: a turn and a move do not.
    pub(crate) fn reflects(&self) -> bool {
        self.flip_x != self.flip_y
    }

    /// The map that takes each point back to where this one took it from.
    pub(crate) fn inverse(&self) -> Affine {
        // A turn is undone by the opposite turn. A turn after one mirror is its own opposite: `F R(-a) = R(a) F`.
        let angle = if self.reflects() { self.angle } else { -self.angle };
        let turn = Affine { angle, flip_x: self.flip_x, flip_y: self.flip_y, t: (0.0, 0.0) };
        let back = turn.apply(self.t);
        Affine { t: (-back.0, -back.1), ..turn }
    }

    /// The map that does `self` and then `outer`.
    pub(crate) fn then(&self, outer: &Affine) -> Affine {
        let sign = if outer.reflects() { -1.0 } else { 1.0 };
        Affine {
            angle: outer.angle + sign * self.angle,
            flip_x: outer.flip_x != self.flip_x,
            flip_y: outer.flip_y != self.flip_y,
            t: outer.apply(self.t),
        }
        .normal()
    }

    /// The pose a shape with pose `own` has once its parent's frame is carried through this map: the pin, the angle and the two flips.
    /// The local pin does not change.
    pub(crate) fn lift(&self, own: &Pose) -> (P, f64, bool, bool) {
        let sign = if self.reflects() { -1.0 } else { 1.0 };
        (self.apply(own.pin), self.angle + sign * own.angle, own.flip_x != self.flip_x, own.flip_y != self.flip_y)
    }
}

/// Whether the cell `name` of `sheet` has a formula, its own or one it inherits: a recalculation gives it its value.
fn has_formula(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    reader
        .resolver()
        .resolve(sheet, &CellAddr::direct(name))
        .and_then(|found| found.formula.cell)
        .is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)))
}

fn push_length(writes: &mut Vec<Write>, sheet: &SheetRef, name: &'static str, was: f64, now: f64) {
    if (now - was).abs() > SAME_PLACE {
        writes.push(Write { sheet: sheet.clone(), name, kind: Kind::Length, value: now });
    }
}

/// The writes that carry a one-dimensional shape.
fn plan_line(reader: &Reader<'_>, item: &Lift, glued: &HashSet<(u32, bool)>, plan: &mut Plan) -> Result<(), Problem> {
    let writes = &mut plan.writes;
    let sheet = SheetRef::Shape(item.at.clone());
    let pose = reader.pose(&sheet);
    if item.by.reflects() {
        return Err(Problem::failed("a connector cannot be carried out of a flipped group yet"));
    }
    for (end, x_cell, y_cell) in [(false, "BeginX", "BeginY"), (true, "EndX", "EndY")] {
        let was = (reader.number(&sheet, x_cell), reader.number(&sheet, y_cell));
        let now = item.by.apply(was);
        if glued.contains(&(item.id, end)) {
            for (name, was, now) in [(x_cell, was.0, now.0), (y_cell, was.1, now.1)] {
                if (now - was).abs() > SAME_PLACE {
                    plan.cached.push((sheet.clone(), name, now));
                }
            }
            continue;
        }
        push_length(writes, &sheet, x_cell, was.0, now.0);
        push_length(writes, &sheet, y_cell, was.1, now.1);
    }
    // The cells a recalculation gives from the ends are left to it; the others are carried.
    if !has_formula(reader, &sheet, "PinX") && !has_formula(reader, &sheet, "PinY") {
        let now = item.by.apply(pose.pin);
        push_length(writes, &sheet, "PinX", pose.pin.0, now.0);
        push_length(writes, &sheet, "PinY", pose.pin.1, now.1);
    }
    let angle = tidy_angle(pose.angle + item.by.angle);
    if same_angle(angle, pose.angle) || has_formula(reader, &sheet, "Angle") {
        return Ok(());
    }
    if along::lies_along(reader, &sheet) {
        plan.along.extend(along::read(reader, &item.at, &pose, &item.by, &mut plan.rows));
    } else {
        writes.push(Write { sheet, name: "Angle", kind: Kind::Angle, value: angle });
    }
    Ok(())
}

/// The writes that carry one shape.
fn plan_one(reader: &Reader<'_>, item: &Lift, glued: &HashSet<(u32, bool)>, plan: &mut Plan) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(item.at.clone());
    if reader.is_one_d(&sheet) {
        return plan_line(reader, item, glued, plan);
    }
    let writes = &mut plan.writes;
    let pose = reader.pose(&sheet);
    let (pin, angle, flip_x, flip_y) = item.by.lift(&pose);
    // Frame-aware pins (including attached text) recalculate in their new parent.
    // Carry their caches exactly as for glued connector ends, retaining the formulas.
    for (name, was, now) in [("PinX", pose.pin.0, pin.0), ("PinY", pose.pin.1, pin.1)] {
        let frame_aware = reader
            .resolver()
            .resolve(&sheet, &CellAddr::direct(name))
            .and_then(|found| found.formula.cell)
            .is_some_and(|cell| parent_coordinate_pin(&cell.formula, name));
        if frame_aware {
            if (now - was).abs() > SAME_PLACE {
                plan.cached.push((sheet.clone(), name, now));
            }
        } else {
            push_length(writes, &sheet, name, was, now);
        }
    }
    let angle = tidy_angle(angle);
    if !same_angle(angle, pose.angle) {
        writes.push(Write { sheet: sheet.clone(), name: "Angle", kind: Kind::Angle, value: angle });
    }
    for (name, was, now) in [("FlipX", pose.flip_x, flip_x), ("FlipY", pose.flip_y, flip_y)] {
        if was != now {
            writes.push(Write { sheet: sheet.clone(), name, kind: Kind::Flag, value: if now { 1.0 } else { 0.0 } });
        }
    }
    Ok(())
}

/// Only a known parent-coordinate projection adjusts itself when reparented. A frame call in
/// an inactive IF arm, a string or arbitrary scalar arithmetic says nothing about the result's frame.
fn parent_coordinate_pin(formula: &FormulaSlot, name: &str) -> bool {
    parent_coordinate_point(formula, name).is_some()
}

pub(in crate::draw) fn parent_coordinate_point<'a>(formula: &'a FormulaSlot, name: &str) -> Option<&'a diacraft_formula::Expr> {
    use diacraft_formula::{BinaryOp, Expr};
    let FormulaSlot::Local(formula) = formula else {
        return None;
    };
    let Ok(expr) = &formula.ast else {
        return None;
    };
    let literal = |e: &Expr| matches!(e, Expr::Number(_)) || matches!(e, Expr::Unary(_, v) if matches!(v.as_ref(), Expr::Number(_)));
    let expr = match expr {
        Expr::Binary(BinaryOp::Add | BinaryOp::Sub, point, offset) if literal(offset) => point.as_ref(),
        other => other,
    };
    let Expr::Call(component) = expr else {
        return None;
    };
    if !component.qualifiers.is_empty() || !component.is(if name == "PinX" { "PNTX" } else { "PNTY" }) {
        return None;
    }
    let [Some(Expr::Call(parent))] = component.args.as_slice() else {
        return None;
    };
    if !parent.qualifiers.is_empty() || !parent.is("PAR") {
        return None;
    }
    let [Some(point)] = parent.args.as_slice() else {
        return None;
    };
    Some(point)
}

/// Carries shapes to the frames they are to be in: writes the cells that change, as a drag writes them. `glued` says which
/// ends of the connectors among them (`(ID, true)` for the end, `(ID, false)` for the begin) are glued: those are not written, their cached values
/// are carried. → for each shape of `items`, in their order, the names of the cells written under it: one pass, so that a caller finds the cells of a
/// shape by its place and does not search the whole list for each shape. The shapes are where `items` says in the document as it is now.
pub(crate) fn lift(doc: &mut Document, items: &[Lift], glued: &HashSet<(u32, bool)>) -> Result<Vec<Vec<&'static str>>, Problem> {
    let mut plan = Plan { writes: Vec::new(), cached: Vec::new(), along: Vec::new(), rows: MAX_CARRIED_ROWS };
    let mut written: Vec<Vec<&'static str>> = Vec::with_capacity(items.len());
    {
        let reader = Reader::new(doc);
        for item in items {
            let (planned, cached, along) = (plan.writes.len(), plan.cached.len(), plan.along.len());
            plan_one(&reader, item, glued, &mut plan)?;
            let names = plan.writes.iter().skip(planned).map(|w| w.name).chain(plan.cached.iter().skip(cached).map(|(_, name, _)| *name));
            let framed: &[&'static str] = if plan.along.len() > along { &along::CHANGED } else { &[] };
            written.push(names.chain(framed.iter().copied()).collect());
        }
    }
    apply(doc, plan.writes)?;
    let cached: Vec<(SheetRef, CellWrite)> = plan
        .cached
        .into_iter()
        .map(|(sheet, name, value)| {
            let edit = CellEdit::Cached { value: Value::from_text(&number_text(value)), error: None, unit: CachedUnit::Keep };
            (sheet, CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Evaluation })
        })
        .collect();
    if !cached.is_empty() {
        doc.write_batch(cached)?;
    }
    along::carry(doc, &plan.along)?;
    Ok(written)
}

/// The cells of a sheet whose formula calls a function that carries a point between frames (`PAR`, `LOC`, `LOCTOLOC`, `LOCTOPAR`, `ANGLETOLOC`,
/// `ANGLETOPAR`): the cells whose value depends on the frame the shape is in. A word of the formula that ends in `PAR(` or `LOC(` is enough; a
/// cell that only seems to call one is worked out once more and comes out as it was.
pub(crate) fn frame_cells(sheet: &Sheet) -> Vec<CellAddr> {
    let calls_one = |formula: &FormulaSlot| match formula {
        FormulaSlot::Local(f) => {
            let upper = f.source.to_ascii_uppercase();
            upper.contains("PAR(") || upper.contains("LOC(")
        }
        _ => false,
    };
    crate::draw::remap::cells(sheet).into_iter().filter(|(_, cell)| calls_one(&cell.formula)).map(|(addr, _)| addr).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/lift/tests.rs"]
mod tests;
