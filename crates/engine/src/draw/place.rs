//! An absolute place for many shapes: the Size & Position window's X and Y (`docs/commands/shapes.md` "Placing shapes").
//!
//! [`place_shapes`] puts the pin of each shape named at `x` and/or `y` on the page: a move of each shape by its own distance, by the rules of
//! [`shape.move`](super::move_shapes) (MOVE-1D), its move locks read (`move_lock.rs`). A member named with its group
//! ends at the place as the group does: the group goes first, and `Ancestry` carries its page shift down. **Cost.** One walk of the page finds the
//! shapes. The frame a shape's groups give it is composed from their poses, **each group's pose read once** for all the shapes in it (`ancestry.rs`).
//! One pass over the `Connect` rows finds the glued ends, and one more walk ([`groups_holding`]) the groups that hold a shape a connector can follow,
//! of which only the outermost of a chain is handed to the routing.

pub mod overlap;

mod ancestry;

pub(super) mod align_box;
pub(super) mod arrange;
pub(super) mod array;
pub(super) mod distribute;
pub(super) mod line_ends;
pub(super) mod placement;
pub(super) mod scale;
pub(super) mod scan;
pub(super) mod select;

use std::collections::HashSet;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, ShapeList, ShapeRef, SheetRef};

use crate::draw::place::ancestry::Ancestry;

use super::move_lock::{self, Held, MoveLock};
use super::read::{Pose, Reader};
use super::route::P;
use super::settle::settle;
use super::{MAX_COORD, Problem, checked};

/// How far a pin may be from the place asked for and count as there (the arithmetic of a turned group is not exact).
const SAME: f64 = 1.0e-9;

/// Nothing taken along.
const NO_SHIFT: P = (0.0, 0.0);

/// A move of the plane that keeps lengths: a turn or a reflection, then a shift. The frame of a shape's parent in the page's is one, being the poses
/// of the groups above it composed.
#[derive(Clone, Copy, Debug)]
struct Iso {
    /// `x' = a x + c y + t.0`, `y' = b x + d y + t.1`.
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    t: P,
}

/// What placing one shape comes to.
enum Plan {
    /// Its pin is at the place already, or it has nothing of its own to move.
    Stays,
    /// Its move locks hold every axis the place asked it to move on: the axes they held.
    Held(MoveLock),
    /// Its pin is not a finite number, or a cell would be written past the page's reach: there is no place to move it from or to.
    Unplaced,
    /// The cells to write, whether the shape is a line, how far its pin goes on the page, and the axes its move locks held.
    Goes { writes: Vec<(&'static str, f64)>, one_d: bool, shift: P, held: MoveLock },
}

/// What a call asks, and what it found out about the page before it began.
struct Want<'a> {
    x: Option<f64>,
    y: Option<f64>,
    /// The ends glued, by line and end (`glue_of`).
    glued_ends: &'a HashSet<(u32, u8)>,
}

/// What a call of [`place_shapes`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Placed {
    /// The shapes that moved.
    pub moved: usize,
    /// The shapes left with no place to move from or to: a pin that, carried through its groups, is not a finite number, or a write that
    /// would put a cell past the page's reach ([`MAX_COORD`]).
    pub unplaced: usize,
    /// The shapes whose `LockMoveX` or `LockMoveY` held them on an axis the place asked for.
    pub locked: Vec<Held>,
}

impl Iso {
    const IDENTITY: Iso = Iso { a: 1.0, b: 0.0, c: 0.0, d: 1.0, t: (0.0, 0.0) };

    /// What a group's pose does to a point of its frame ([`Pose::up`]).
    fn of_pose(pose: &Pose) -> Iso {
        let (a, b) = pose.up_vector((1.0, 0.0));
        let (c, d) = pose.up_vector((0.0, 1.0));
        Iso { a, b, c, d, t: pose.up((0.0, 0.0)) }
    }

    fn point(&self, p: P) -> P {
        (self.a * p.0 + self.c * p.1 + self.t.0, self.b * p.0 + self.d * p.1 + self.t.1)
    }

    /// `self` applied after `inner`.
    fn after(&self, inner: &Iso) -> Iso {
        Iso {
            a: self.a * inner.a + self.c * inner.b,
            b: self.b * inner.a + self.d * inner.b,
            c: self.a * inner.c + self.c * inner.d,
            d: self.b * inner.c + self.d * inner.d,
            t: self.point(inner.t),
        }
    }

    /// A distance of the page as the frame has it: the turn undone. The matrix is a turn or a reflection, so its inverse is its transpose.
    fn vector_in(&self, v: P) -> P {
        (self.a * v.0 + self.b * v.1, self.c * v.0 + self.d * v.1)
    }

    /// A distance of the frame as the page has it: the inverse of [`Iso::vector_in`].
    fn vector_out(&self, v: P) -> P {
        (self.a * v.0 + self.c * v.1, self.b * v.0 + self.d * v.1)
    }
}

/// Which ends of which lines a `Connect` row of the page glues: by the line's `ID`, 0 for the begin and 1 for the end, as `plan_ends` of `shape.move`
/// tells them (the row names the end's x cell). And the `ID`s that any row names, as a line or as the shape it is glued to. One pass over the rows.
fn glue_of(doc: &Document, page: u32) -> (HashSet<(u32, u8)>, HashSet<u32>) {
    let (mut ends, mut named) = (HashSet::new(), HashSet::new());
    let Some(p) = doc.page(page) else { return (ends, named) };
    for c in p.connects.iter() {
        crate::tally::draw::connect_row_read();
        named.insert(c.from_sheet);
        named.insert(c.to_sheet);
        match c.from_cell.as_deref() {
            Some("BeginX") => ends.insert((c.from_sheet, 0)),
            Some("EndX") => ends.insert((c.from_sheet, 1)),
            _ => false,
        };
    }
    (ends, named)
}

/// The `ID`s of the groups among `groups` (shapes named, with members) that hold a shape that a `Connect` row names (`connected`) among their members, at
/// any depth: **one walk of the page** that passes "a shape below is connected" up from each list of members to its group when the list is done, and
/// stops where the page's limits do (`scan`'s). A group counts once, by the first shape of its `ID` in document order, as `scan` finds shapes. Nothing is
/// walked when no row names a shape or no group is named.
fn groups_holding(doc: &Document, page: u32, groups: &HashSet<u32>, connected: &HashSet<u32>) -> HashSet<u32> {
    /// A list of shapes being walked: where it is, whether a shape in it or below it is connected, and the group it is the members of, if one that is
    /// named and is to be told.
    struct Walk<'a> {
        list: &'a ShapeList,
        at: usize,
        holds: bool,
        tell: Option<u32>,
    }
    let mut holding = HashSet::new();
    let Some(top) = doc.page(page).map(|p| &p.shapes) else { return holding };
    if groups.is_empty() || connected.is_empty() {
        return holding;
    }
    let (mut first, mut visited) = (HashSet::new(), 0_usize);
    let mut stack = vec![Walk { list: top, at: 0, holds: false, tell: None }];
    while let Some(walk) = stack.last_mut() {
        let Some(shape) = walk.list.get(walk.at) else {
            // The list is done: its group holds a connected shape if one in it did, and so does the list above if this group is itself connected or holds one.
            if let Some(done) = stack.pop() {
                if let Some(id) = done.tell.filter(|_| done.holds) {
                    holding.insert(id);
                }
                if let Some(above) = stack.last_mut() {
                    above.holds |= done.holds;
                }
            }
            continue;
        };
        walk.at = walk.at.saturating_add(1);
        visited = visited.saturating_add(1);
        crate::tally::draw::node_walked();
        if visited > MAX_SHAPES_PER_PAGE {
            break;
        }
        walk.holds |= connected.contains(&shape.id);
        let tell = (groups.contains(&shape.id) && first.insert(shape.id)).then_some(shape.id);
        if stack.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push(Walk { list: &shape.children, at: 0, holds: false, tell });
        }
    }
    holding
}

/// What it takes to put the pin of the shape `id` at `at` at the place asked for. `frame` is its parent's in the page's, and `carried` how far the groups
/// above it that are placed too have already taken it along the page.
fn plan_shape(reader: &Reader<'_>, id: u32, at: &ShapeRef, (frame, carried): (Iso, P), want: &Want<'_>) -> Plan {
    let sheet = SheetRef::Shape(at.clone());
    let pin = reader.pose(&sheet).pin;
    let on_page = frame.point(pin);
    let now = (on_page.0 + carried.0, on_page.1 + carried.1);
    if !(now.0.is_finite() && now.1.is_finite()) {
        return Plan::Unplaced;
    }
    // Where each axis asked for goes, if it has to move.
    let (to_x, to_y) = (want.x.filter(|x| (x - now.0).abs() > SAME), want.y.filter(|y| (y - now.1).abs() > SAME));
    if to_x.is_none() && to_y.is_none() {
        return Plan::Stays;
    }
    let by_page = (to_x.map_or(0.0, |x| x - now.0), to_y.map_or(0.0, |y| y - now.1));
    let (dx, dy) = frame.vector_in(by_page);
    // A move by less than `SAME` on an axis is no move there (the arithmetic of a turned group), and is not held by a lock either.
    let (dx, dy) = (if dx.abs() > SAME { dx } else { 0.0 }, if dy.abs() > SAME { dy } else { 0.0 });
    // The axes the shape's move locks hold are not moved: the pin goes on the page only as far as the rest of the move takes it.
    let ((dx, dy), held) = MoveLock::of(reader, &sheet).hold((dx, dy));
    let by_page = if held.any() { frame.vector_out((dx, dy)) } else { by_page };
    let (move_x, move_y) = (dx != 0.0, dy != 0.0);
    let one_d = reader.is_one_d(&sheet);
    let mut writes: Vec<(&'static str, f64)> = Vec::new();
    if one_d {
        // The ends that are not glued move; `PinX` and `PinY` follow by their formulas (MOVE-1D).
        for (which, x_cell, y_cell) in [(0_u8, "BeginX", "BeginY"), (1_u8, "EndX", "EndY")] {
            if want.glued_ends.contains(&(id, which)) {
                continue;
            }
            if move_x {
                writes.push((x_cell, reader.number(&sheet, x_cell) + dx));
            }
            if move_y {
                writes.push((y_cell, reader.number(&sheet, y_cell) + dy));
            }
        }
    } else {
        // A shape at the top of the page has the number asked for, and not the sum of its pin and a distance, which is not that number to the last digit.
        let top = at.path.len() == 1;
        if move_x {
            writes.push(("PinX", to_x.filter(|_| top).unwrap_or(pin.0 + dx)));
        }
        if move_y {
            writes.push(("PinY", to_y.filter(|_| top).unwrap_or(pin.1 + dy)));
        }
    }
    if writes.iter().any(|(_, value)| !(value.is_finite() && value.abs() <= MAX_COORD)) {
        return Plan::Unplaced;
    }
    if writes.is_empty() {
        return if held.any() { Plan::Held(held) } else { Plan::Stays };
    }
    Plan::Goes { writes, one_d, shift: if one_d { NO_SHIFT } else { by_page }, held }
}

/// Puts the pin of each shape named at `x` and/or `y` on the page, in the page's drawing units. → how many shapes moved: a shape that
/// is there already, or has nothing of its own to move, is not counted and not written, and when none moves the document is not touched; and how many
/// were left because their pin is not a number.
///
/// A line with one end glued moves its free end by the distance its pin was to go, so its pin goes half as far: a line from 0 to 2 with its begin
/// glued, placed at x = 10, runs from 0 to 11 and its pin is at 5.5.
pub fn place_shapes(doc: &mut Document, page: u32, ids: &[u32], x: Option<f64>, y: Option<f64>) -> Result<Placed, Problem> {
    if x.is_none() && y.is_none() {
        return Err(Problem::bad("give `x`, `y` or both"));
    }
    for (name, value) in [("x", x), ("y", y)] {
        if let Some(value) = value {
            checked(name, value)?;
        }
    }
    let before = doc.clone();
    let (_, found) = scan::named(doc, page, ids)?;
    let (glued_ends, connected) = glue_of(doc, page);
    let groups: HashSet<u32> = found.iter().filter(|(_, at)| doc.shape(at).is_some_and(|s| !s.children.is_empty())).map(|(id, _)| *id).collect();
    let holding = groups_holding(doc, page, &groups, &connected);
    let want = Want { x, y, glued_ends: &glued_ends };
    let mut plan: Vec<(SheetRef, &'static str, f64)> = Vec::new();
    let mut touched: Vec<u32> = Vec::new();
    // How far each shape that went goes on the page: the callouts tied to it follow.
    let mut shifts: Vec<(u32, ShapeRef, P)> = Vec::new();
    let mut placed = Placed::default();
    {
        let reader = Reader::new(doc);
        let mut above = Ancestry::new();
        // The last group handed to the routing: the groups in it that are handed on after it are in its subtree, which is theirs.
        let mut last_touched: Option<&ShapeRef> = None;
        for (id, at) in &found {
            let frame = above.parent_frame(&reader, at);
            let (writes, one_d, shift) = match plan_shape(&reader, *id, at, frame, &want) {
                Plan::Stays => continue,
                Plan::Held(axes) => {
                    placed.locked.push(move_lock::held_one(doc, at, *id, axes, true));
                    continue;
                }
                Plan::Unplaced => {
                    placed.unplaced = placed.unplaced.saturating_add(1);
                    continue;
                }
                Plan::Goes { writes, one_d, shift, held } => {
                    if held.any() {
                        placed.locked.push(move_lock::held_one(doc, at, *id, held, false));
                    }
                    (writes, one_d, shift)
                }
            };
            let sheet = SheetRef::Shape(at.clone());
            plan.extend(writes.into_iter().map(|(name, value)| (sheet.clone(), name, value)));
            placed.moved = placed.moved.saturating_add(1);
            if !one_d {
                shifts.push((*id, at.clone(), shift));
            }
            let is_group = groups.contains(id);
            if is_group {
                above.went(at, shift);
            }
            // The routing is handed the shapes it can have work for: a shape a connector is glued to or that is one (a connector, or a group that holds
            // one or that holds a shape one is glued to). It looks each up from the top of the page.
            let follows = connected.contains(id) || holding.contains(id) || (one_d && reader.is_routed(&sheet));
            let inside = is_group && last_touched.is_some_and(|g| at.path.len() > g.path.len() && at.path.starts_with(&g.path));
            if follows && !inside {
                touched.push(*id);
                if is_group {
                    last_touched = Some(at);
                }
            }
        }
    }
    if plan.is_empty() {
        return Ok(placed);
    }
    crate::draw::pen::oned::write_planned(doc, plan)?;
    settle(doc, &before, page, &touched, &[])?;
    // The callouts tied to the shapes placed go the same way, in the same edit, and so do a container's members, as far as their own locks let them.
    let follow = super::callouts::followers_held(doc, page, &shifts, &HashSet::new())?;
    if !follow.shapes.is_empty() {
        super::shapes::move_planned(doc, page, &follow.shapes, 0, &follow.locks)?;
    }
    Ok(placed)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/place/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/engine/src/draw/place/kani_proofs.rs"]
mod kani_proofs;
