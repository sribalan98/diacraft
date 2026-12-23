//! **A callout locked against deletion stays** when the shape it is tied to goes (`docs/commands/containers.md`): it loses its tie, it keeps
//! its own callouts, and it is named with the shapes passed over.

use std::collections::{BTreeSet, HashSet};

use diacraft_doc::{CellAddr, CellEdit, Document, MAX_SHAPES_PER_PAGE, Owner, ShapeRef, SheetRef};

use super::{DeleteExtra, delete_extra, delete_extra_but, each_in, holds_tip, subtree_callouts, tip_addr, with_callouts};
use crate::draw::protect::{Lock, is_on};
use crate::draw::scan::scan;
use crate::draw::ties::{TARGET, Ties};
use crate::draw::{Problem, read::Reader};
use crate::stencil::free_tip_cells;

/// [`delete_extra_but`] less the callouts locked against deletion: those stay, tied to nothing, and are given with their `ID`s and places.
pub(crate) fn delete_extra_held(
    doc: &Document,
    page: u32,
    paths: &[Vec<u32>],
    gone: &BTreeSet<u32>,
    stays: &BTreeSet<u32>,
) -> Result<(DeleteExtra, Vec<(u32, ShapeRef)>), Problem> {
    let first = delete_extra_but(doc, page, paths, gone, stays)?;
    let reader = Reader::new(doc);
    let held: Vec<(u32, ShapeRef)> = first
        .paths
        .iter()
        .filter_map(|path| {
            let at = ShapeRef { owner: Owner::Page(page), path: path.clone() };
            let id = doc.shape(&at)?.id;
            locked_against_delete(&reader, &at).then_some((id, at))
        })
        .collect();
    if held.is_empty() {
        return Ok((first, held));
    }
    let mut stays = stays.clone();
    stays.extend(held.iter().map(|(id, _)| *id));
    let mut extra = delete_extra_but(doc, page, paths, gone, &stays)?;
    let going: HashSet<u32> = gone.iter().chain(&extra.gone).copied().collect();
    for (id, at) in &held {
        extra.writes.extend(let_go_writes(doc, &reader, *id, at, &going)?);
    }
    Ok((extra, held))
}

/// Whether the shape at `at`, or a shape inside it, has a callout tied to it.
pub(crate) fn has_callouts(doc: &Document, at: &ShapeRef) -> Result<bool, Problem> {
    let Some(shape) = doc.shape(at) else { return Ok(false) };
    let mut callouts = Vec::new();
    let mut visits = MAX_SHAPES_PER_PAGE;
    subtree_callouts(shape, &mut visits, &mut HashSet::new(), &mut callouts)?;
    Ok(!callouts.is_empty())
}

/// Whether the shape at `at` is locked against deletion.
fn locked_against_delete(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    is_on(reader, &SheetRef::Shape(at.clone()), Lock::Delete)
}

/// The writes that tie to nothing the callout `callout` at `at`, which stays while the shapes `going` are deleted: its mark of the one it points at goes, and the end of its leader
/// is held where it is in the callout's own frame (as [`super::untie`]). None for a callout whose target stays.
fn let_go_writes(
    doc: &Document,
    reader: &Reader<'_>,
    callout: u32,
    at: &ShapeRef,
    going: &HashSet<u32>,
) -> Result<Vec<(SheetRef, CellAddr, CellEdit)>, Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let mut ties = Ties::of_sheet(reader, &sheet);
    if !ties.retain_sheets(TARGET, |target| !going.contains(&target)) {
        return Ok(Vec::new());
    }
    ties.check_rewritable(callout)?;
    let mut writes = vec![ties.write(sheet.clone())];
    if ties.targets(TARGET).is_empty() && doc.shape(at).is_some_and(|shape| holds_tip(doc, at, shape)) {
        let tip = (reader.addr_number(&sheet, &tip_addr("X")), reader.addr_number(&sheet, &tip_addr("Y")));
        writes.extend(free_tip_cells(tip).into_iter().map(|(name, cell)| (sheet.clone(), tip_addr(name), CellEdit::Cell(cell))));
    }
    Ok(writes)
}

/// The callouts that stay, tied to nothing, when the shapes `ids` of page `page` are deleted.
pub(crate) fn staying(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let found = scan(doc, page, &wanted)?.found;
    let mut paths = Vec::with_capacity(found.len());
    let mut gone = BTreeSet::new();
    let mut visits = MAX_SHAPES_PER_PAGE;
    for at in found.into_values() {
        if let Some(shape) = doc.shape(&at) {
            each_in(shape, &mut visits, |s| {
                gone.insert(s.id);
                Ok(())
            })?;
        }
        paths.push(at.path);
    }
    paths.sort();
    // The first of the two askings is enough: only the callouts themselves are wanted.
    let extra = delete_extra(doc, page, &paths, &gone)?;
    let reader = Reader::new(doc);
    Ok(extra
        .paths
        .iter()
        .filter_map(|path| {
            let at = ShapeRef { owner: Owner::Page(page), path: path.clone() };
            let id = doc.shape(&at)?.id;
            locked_against_delete(&reader, &at).then_some((id, at))
        })
        .collect())
}

/// What a cut takes off the page of the shapes named, with their callouts ([`with_callouts`]): not a callout locked against deletion, which stays, nor the callouts of that one.
pub(crate) fn with_callouts_going(doc: &Document, page: u32, shapes: Vec<(u32, ShapeRef)>) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let named: Vec<u32> = shapes.iter().map(|(id, _)| *id).collect();
    let all = with_callouts(doc, page, shapes)?;
    // No callout comes with them: the page is not walked again to ask which would stay.
    if all.len() == named.len() {
        return Ok(all);
    }
    let stay = staying(doc, page, &named)?;
    if stay.is_empty() {
        return Ok(all);
    }
    let held: HashSet<u32> = with_callouts(doc, page, stay)?.into_iter().map(|(id, _)| id).collect();
    let named: HashSet<u32> = named.into_iter().collect();
    Ok(all.into_iter().filter(|(id, _)| named.contains(id) || !held.contains(id)).collect())
}
