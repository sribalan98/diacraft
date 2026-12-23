//! The phases of removing layers: the shapes only the removed layers hold, the rows that close up, and the lists written again.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, ShapeRef, SheetRef, Value};

use super::{Walk, key, member_text, refuse_locked_in_group, walk_members};
use crate::draw::protect::Deletable;
use crate::draw::sheet_follow::{Fate, Remap, follow};
use crate::draw::{Problem, page_mut, write_cells};

/// The shapes only on the removed layers, taken before any list changes.
pub(super) fn removed_shapes(
    doc: &Document,
    page: u32,
    known: &HashSet<u32>,
    gone: &BTreeSet<u32>,
    delete_shapes_too: bool,
    lookups: &mut u64,
) -> Result<(Walk, Option<Deletable>, Vec<u32>), Problem> {
    let walk = walk_members(doc, page, true)?;
    let doomed: Vec<u32> = if delete_shapes_too {
        walk.listed
            .iter()
            .filter(|(_, _, list)| {
                *lookups = (*lookups).saturating_add(list.len() as u64);
                let mut any = false;
                for ix in list {
                    if gone.contains(ix) {
                        any = true;
                    } else if known.contains(ix) {
                        return false;
                    }
                }
                any
            })
            .map(|(_, id, _)| *id)
            .collect()
    } else {
        Vec::new()
    };
    let split = if doomed.is_empty() {
        None
    } else if delete_shapes_too {
        Some(crate::draw::protect::deletable_for(doc, page, &doomed, "deleted")?)
    } else {
        None
    };
    let taken = split.as_ref().map(crate::draw::protect::Deletable::taken).unwrap_or_default();
    refuse_locked_in_group(doc, page, &taken, "deleted")?;
    Ok((walk, split, taken))
}

/// The numbers that stay move up by the removed numbers below them: a search of the sorted removed numbers.
pub(super) fn renumbering(removed: &[u32]) -> impl Fn(u32) -> Option<u32> + '_ {
    move |ix| match removed.binary_search(&ix) {
        Ok(_) => None,
        Err(below) => ix.checked_sub(u32::try_from(below).unwrap_or(u32::MAX)),
    }
}

/// The formulas that name a row of the page's table by its number follow the rows as they are numbered again, as `sheet.delete_row` has them follow, and one that
/// names a removed layer reads `#REF!`. Asked before the rows close up, while a reference still finds its row. → the pages a formula was written on.
pub(super) fn follow_rows(doc: &mut Document, page: u32, renumber: &impl Fn(u32) -> Option<u32>) -> Result<BTreeSet<u32>, Problem> {
    let mut remap = Remap::new(SheetRef::Page(page), key().name.as_str());
    remap.rows_of = Some(None);
    let section = doc.page(page).and_then(|p| p.sheet.section(&key()));
    let numbers = section.into_iter().flat_map(|s| s.rows.iter().filter_map(|row| row.ix));
    remap.rows = numbers
        .filter_map(|ix| match renumber(ix) {
            None => Some((ix, Fate::Goes)),
            Some(to) => (to != ix).then_some((ix, Fate::To(to))),
        })
        .collect();
    Ok(follow(doc, &remap)?.pages)
}

/// The page's own rows: the removed ones go and the rest close up.
pub(super) fn close_page_rows(doc: &mut Document, page: u32, gone: &BTreeSet<u32>, renumber: &impl Fn(u32) -> Option<u32>) -> Result<(), Problem> {
    let page_part = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    let sheet = Arc::make_mut(&mut page_part.sheet);
    let section = sheet.section_mut(&key())?;
    section.retain_rows(|row| row.ix.is_none_or(|ix| !gone.contains(&ix)));
    for row in section.rows.iter_mut() {
        if let Some(ix) = row.ix
            && let Some(moved) = renumber(ix)
            && moved != ix
        {
            Arc::make_mut(row).ix = Some(moved);
        }
    }
    Ok(())
}

/// Every list that changes is written again, in the numbers that stay.
pub(super) fn write_lists(
    doc: &mut Document,
    page: u32,
    listed: &[(Vec<u32>, u32, Vec<u32>)],
    renumber: &impl Fn(u32) -> Option<u32>,
    lookups: &mut u64,
) -> Result<usize, Problem> {
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    for (path, _, list) in listed {
        *lookups = (*lookups).saturating_add(list.len() as u64);
        let next: BTreeSet<u32> = list.iter().filter_map(|ix| renumber(*ix)).collect();
        if next.iter().copied().eq(list.iter().copied()) {
            continue;
        }
        writes.push((
            SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: path.clone() }),
            CellAddr::direct("LayerMember"),
            CellEdit::Value(Value::from_text(&member_text(&next))),
        ));
    }
    let lists_written = writes.len();
    write_cells(doc, writes)?;
    Ok(lists_written)
}
