//! What became of the connection points of a master's shapes when the master is put back: for each shape of the old master that the new one has too, which row of its `Connection` section
//! is which now.
//!
//! **A row has no identity of its own in a file** (the section is keyed by `IX`, and deleting a row moves the ones after it up), so a row is found again by what it holds: the rows of the old
//! section are matched to the rows of the new one that hold the same cells (the first unmatched one of the same content, in order), and the rows left over on both sides are matched by
//! place when there are as many of them (a row that was edited in place), else the old ones are lost. A shape whose rows cannot be told apart this way (a row with no `IX`) is left alone and
//! said so.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use diacraft_doc::{MAX_SHAPE_DEPTH, Row, SectionKey, Shape, ShapeList};

use crate::draw::Problem;
use crate::draw::conn_refs::{Fate, RowEntry, RowMap};
use crate::stencil::document_stencil::MAX_SCANNED_SHAPES;

/// What became of the connection points of one shape of the master.
pub(super) struct PointChange {
    /// The `ID` of the shape in the master.
    pub shape: u32,
    pub map: RowMap,
    /// The `IX` of the old rows that have no row now.
    pub lost: Vec<u32>,
}

/// The rows of the `Connection` section of a shape with their `IX`, or `None` when a row has no `IX` (the rows cannot be followed).
fn rows_of(shape: &Shape) -> Option<Vec<(u32, Arc<Row>)>> {
    let Some(section) = shape.sheet.section(&SectionKey::new("Connection", None)) else { return Some(Vec::new()) };
    section.rows.iter().map(|row| row.ix.map(|ix| (ix, Arc::clone(row)))).collect()
}

/// What a row holds, as text: two rows with the same key hold the same.
fn key_of(row: &Row) -> String {
    format!("{:?}|{:?}|{}|{:?}", row.name, row.row_type, row.del, row.cells)
}

/// The fate of each old row of a shape: kept at the `IX` of the row of the same content, or of the row at its place when the unmatched are as many on both sides, or lost.
fn match_rows(old: &[(u32, Arc<Row>)], new: &[(u32, Arc<Row>)]) -> Vec<RowEntry> {
    let mut by_key: HashMap<String, VecDeque<usize>> = HashMap::new();
    for (at, (_, row)) in new.iter().enumerate() {
        by_key.entry(key_of(row)).or_default().push_back(at);
    }
    let mut found: Vec<Option<usize>> = old.iter().map(|(_, row)| by_key.get_mut(&key_of(row)).and_then(VecDeque::pop_front)).collect();
    let mut taken = vec![false; new.len()];
    for at in found.iter().flatten() {
        if let Some(slot) = taken.get_mut(*at) {
            *slot = true;
        }
    }
    let loose_old: Vec<usize> = (0..old.len()).filter(|at| found.get(*at).is_some_and(Option::is_none)).collect();
    let loose_new: Vec<usize> = (0..new.len()).filter(|at| taken.get(*at) == Some(&false)).collect();
    if loose_old.len() == loose_new.len() {
        for (o, n) in loose_old.iter().zip(&loose_new) {
            if let Some(slot) = found.get_mut(*o) {
                *slot = Some(*n);
            }
        }
    }
    old.iter()
        .zip(&found)
        .map(|((ix, row), at)| {
            let fate = match at.and_then(|at| new.get(at)) {
                Some((now, _)) => Fate::Kept(*now),
                None => Fate::Removed(None),
            };
            RowEntry { index: *ix, name: row.name.as_deref().map(str::to_owned), fate }
        })
        .collect()
}

/// Every shape of `list`, nested ones too, as `(ID, shape)`, the first of an `ID` counted: no more than [`MAX_SCANNED_SHAPES`] are read.
pub(super) fn shapes_by_id(list: &ShapeList) -> Result<HashMap<u32, Arc<Shape>>, Problem> {
    let mut found = HashMap::new();
    let mut read = 0_usize;
    let mut work: Vec<(&ShapeList, usize)> = vec![(list, 1)];
    while let Some((list, depth)) = work.pop() {
        for shape in list.iter().filter(|s| !s.del) {
            read = read.saturating_add(1);
            if read > MAX_SCANNED_SHAPES {
                return Err(Problem::failed("The master has too many shapes to follow its connection points: nothing was changed."));
            }
            found.entry(shape.id).or_insert_with(|| Arc::clone(shape));
            if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                work.push((&shape.children, depth + 1));
            }
        }
    }
    Ok(found)
}

/// What changed in the connection points of the shapes that `old` and `new` both hold, and the `ID`s of the shapes whose rows could not be followed.
pub(super) fn diff(old: &ShapeList, new: &ShapeList) -> Result<(Vec<PointChange>, Vec<u32>), Problem> {
    let was = shapes_by_id(old)?;
    let now = shapes_by_id(new)?;
    let mut ids: Vec<&u32> = now.keys().filter(|id| was.contains_key(*id)).collect();
    ids.sort_unstable();
    let (mut changes, mut unreadable) = (Vec::new(), Vec::new());
    for id in ids {
        let (Some(before), Some(after)) = (was.get(id), now.get(id)) else { continue };
        if Arc::ptr_eq(&before.sheet, &after.sheet) {
            continue;
        }
        let (Some(old_rows), Some(new_rows)) = (rows_of(before), rows_of(after)) else {
            unreadable.push(*id);
            continue;
        };
        if old_rows.is_empty() {
            continue;
        }
        let entries = match_rows(&old_rows, &new_rows);
        let lost: Vec<u32> = entries.iter().filter(|e| matches!(e.fate, Fate::Removed(_))).map(|e| e.index).collect();
        let map = RowMap::new(entries)?;
        if !map.is_identity() {
            changes.push(PointChange { shape: *id, map, lost });
        }
    }
    Ok((changes, unreadable))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/master_window/points/tests.rs"]
mod tests;
