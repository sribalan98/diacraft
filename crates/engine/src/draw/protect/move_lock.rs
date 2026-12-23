//! The move locks: where a move a person asks for meets `LockMoveX` and `LockMoveY` (`docs/commands/shapes.md` "The move locks").
//!
//! This is the one place the rule is: every move a person asks for (`shape.move`, `shape.place`, `shape.align`, `shape.distribute`) goes through
//! [`MoveLock::hold`] for each shape it names, and through `left_of` for each member of a container that goes along (`callouts/following.rs`). An axis
//! is one of the frame the shape's pin is in, and a cell an axis holds is not written. Nothing else that changes a place reads a lock: glue, guides, the
//! layouts, a drop, a paste, a resize, a turn, a write in the ShapeSheet. Auto Align reads them for itself (
//! `relayout/align.rs`). A locked member goes with its group. The answer lists the shapes named that were held, with words ([`held_words`]); a move the
//! locks held to nothing is no undo step.

mod drag_holds;
mod held;

pub use drag_holds::{DragHolds, MAX_LISTED};
pub use held::Held;

use diacraft_doc::{Document, ShapeRef, SheetRef};

use crate::draw::Problem;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scan;

/// The most characters of a shape's name the words hold.
const NAME_CHARS: usize = 64;

/// Which axes of a shape's own move its locks hold: `LockMoveX` and `LockMoveY`, on when their value is not 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MoveLock {
    /// `LockMoveX`: left and right.
    pub x: bool,
    /// `LockMoveY`: up and down.
    pub y: bool,
}

impl MoveLock {
    /// No lock.
    pub(crate) const NONE: MoveLock = MoveLock { x: false, y: false };

    /// The locks of the shape `sheet` as they work out now (its own cells, its master's, its styles').
    pub(crate) fn of(reader: &Reader<'_>, sheet: &SheetRef) -> MoveLock {
        let on = |cell: &str| reader.number(sheet, cell) != 0.0;
        MoveLock { x: on("LockMoveX"), y: on("LockMoveY") }
    }

    /// Whether either axis is held.
    pub(crate) fn any(self) -> bool {
        self.x || self.y
    }

    /// The distance `d` of the shape's own move (in the frame of its parent, the frame its cells are in) with each axis this lock holds taken out → what is left of it,
    /// and the axes on which the lock took out more than nothing (an axis the move did not ask for is not said to be held).
    pub fn hold(self, d: P) -> (P, MoveLock) {
        let kept = (if self.x { 0.0 } else { d.0 }, if self.y { 0.0 } else { d.1 });
        (kept, MoveLock { x: self.x && d.0 != 0.0, y: self.y && d.1 != 0.0 })
    }

    /// The words for the axes: "left and right", "up and down", or "in any direction".
    fn words(self) -> &'static str {
        match (self.x, self.y) {
            (true, false) => "left and right",
            (false, true) => "up and down",
            _ => "in any direction",
        }
    }
}

/// The name a shape is shown by in the words: its name, else its universal name, else `Sheet.<ID>`, cut to [`NAME_CHARS`].
pub(crate) fn shown_name(doc: &Document, at: &ShapeRef, id: u32) -> String {
    let shape = doc.shape(at);
    let named = shape.and_then(|s| s.name.as_deref().filter(|n| !n.is_empty()).or_else(|| s.name_u.as_deref().filter(|n| !n.is_empty())));
    named.map_or_else(|| format!("Sheet.{id}"), |name| name.chars().take(NAME_CHARS).collect())
}

/// Holds a person's move of the shapes named: `paths` are the shapes, each with where it is and the distance it is to go on the page, and each distance
/// becomes what is left of it once the shape's locks have held their axes (carried into the frame of the shape's parent and back, for a member of a group). → the locks of
/// each shape, in the order of `paths` (for the writes, which leave the cells of a held axis alone), and the shapes held, with their names.
pub(crate) fn hold_named(doc: &Document, paths: &mut [(u32, ShapeRef, P)]) -> (Vec<MoveLock>, Vec<Held>) {
    let reader = Reader::new(doc);
    let mut locks = Vec::with_capacity(paths.len());
    let mut held = Vec::new();
    for (id, at, d) in paths.iter_mut() {
        let lock = MoveLock::of(&reader, &SheetRef::Shape(at.clone()));
        locks.push(lock);
        let Some((left, axes, stayed)) = held_distance(&reader, at, lock, *d) else { continue };
        *d = left;
        held.push(Held { id: *id, name: shown_name(doc, at, *id), axes, stayed });
    }
    (locks, held)
}

/// What the locks `lock` of the shape at `at` leave of a distance `d` on the page: the distance, the axes on which a lock took out more than nothing, and whether nothing is left.
/// `None` when the locks take nothing out of it.
fn held_distance(reader: &Reader<'_>, at: &ShapeRef, lock: MoveLock, d: P) -> Option<(P, MoveLock, bool)> {
    if !lock.any() {
        return None;
    }
    // The distance in the frame the shape's cells are in: the page's for a shape at the top of the page, and exactly so (no turn to carry it through).
    let top = at.path.len() <= 1;
    let own = if top { d } else { reader.vector_from_page(at, d) };
    let (kept, axes) = lock.hold(own);
    if !axes.any() {
        return None;
    }
    let left = if top { kept } else { reader.parent_vector_to_page(at, kept) };
    Some((left, axes, kept == (0.0, 0.0)))
}

/// What the locks `lock` of the shape at `at` leave of a distance `d` on the page.
pub(in crate::draw) fn left_of(reader: &Reader<'_>, at: &ShapeRef, lock: MoveLock, d: P) -> P {
    held_distance(reader, at, lock, d).map_or(d, |(left, ..)| left)
}

/// The [`DragHolds`] of the shapes `ids` of `page` that a drag moves (a copy-drag takes no lock: its copies are new shapes).
pub fn drag_holds(doc: &Document, page: u32, ids: &[u32]) -> Result<DragHolds, Problem> {
    let mut out = DragHolds::default();
    if ids.is_empty() {
        return Ok(out);
    }
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    let (mut found, mut all) = (false, (true, true));
    for id in ids {
        let Some(at) = named.get(*id) else { continue };
        found = true;
        let lock = MoveLock::of(&reader, &SheetRef::Shape(at.clone()));
        let image = |d: P| left_of(&reader, at, lock, d);
        let (x, y) = (image((1.0, 0.0)), image((0.0, 1.0)));
        all = (all.0 && x == (0.0, 0.0), all.1 && y == (0.0, 0.0));
        if lock.any() {
            out.held.insert(*id, [x, y]);
        }
    }
    out.all = (found && all.0, found && all.1);
    Ok(out)
}

/// One shape held, for a caller that plans its own writes (`shape.place`): its name read here.
pub(crate) fn held_one(doc: &Document, at: &ShapeRef, id: u32, axes: MoveLock, stayed: bool) -> Held {
    Held { id, name: shown_name(doc, at, id), axes, stayed }
}

/// The words of a move's answer for the shapes its locks held: one shape by its name, its axes and what it did; several, up to five named with their axes,
/// and how many more. `None` when none was held.
pub fn held_words(held: &[Held]) -> Option<String> {
    const NAMED: usize = 5;
    match held {
        [] => None,
        [one] => Some(one.words()),
        _ => {
            let named: Vec<String> = held.iter().take(NAMED).map(|h| format!("{} ({})", h.name, h.axes.words())).collect();
            let more = held.len().saturating_sub(NAMED);
            let tail = if more > 0 { format!(", and {more} more") } else { String::new() };
            Some(format!(
                "{} shapes are locked against moving, so each moved only along an axis it is free on, or was left where it was: {}{tail}",
                held.len(),
                named.join(", ")
            ))
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/protect/move_lock/tests.rs"]
mod tests;
