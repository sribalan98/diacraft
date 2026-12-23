//! The shapes a turn or a flip leaves alone for a lock.

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::{Lock, Passed, Why, is_on, name_of, refusal};
use crate::draw::Problem;
use crate::draw::read::Reader;

/// The lock that keeps the shape `sheet` from a turn or a flip: `LockRotate`, and on a line also `LockWidth`, which keeps its length and its direction, `LockBegin` and `LockEnd`,
/// which keep an end where it is. `None` for a free shape.
pub(crate) fn turn_lock(reader: &Reader<'_>, sheet: &SheetRef, one_d: bool) -> Option<Lock> {
    let locks: &[Lock] = if one_d { &[Lock::Rotate, Lock::Width, Lock::Begin, Lock::End] } else { &[Lock::Rotate] };
    locks.iter().copied().find(|lock| is_on(reader, sheet, *lock))
}

/// The shapes of `targets` (each its `ID`, where it is and whether it is a line) that a turn or a flip leaves alone, each by the name of its own lock.
pub(crate) fn turn_passed<'a>(doc: &Document, reader: &Reader<'_>, targets: impl Iterator<Item = (u32, &'a ShapeRef, bool)>) -> Vec<Passed> {
    targets
        .filter_map(|(id, at, one_d)| {
            let lock = turn_lock(reader, &SheetRef::Shape(at.clone()), one_d)?;
            Some(Passed { id, name: name_of(doc, at, id), why: Why::Own(lock) })
        })
        .collect()
}

/// The refusal of a turn every shape of which a lock keeps: the words where `LockRotate` keeps them all, else each shape by its lock.
pub(crate) fn turn_refusal(passed: &[Passed]) -> Problem {
    if passed.iter().any(|p| p.why != Why::Own(Lock::Rotate)) {
        return refusal(passed, "turned");
    }
    let named: Vec<String> = passed.iter().map(|p| p.id.to_string()).collect();
    let one = passed.len() == 1;
    Problem::failed(format!(
        "{} locked against turning (`LockRotate`): shape {}; clear the lock to turn {}",
        if one { "the shape is" } else { "the shapes are" },
        named.join(", "),
        if one { "it" } else { "them" }
    ))
}
