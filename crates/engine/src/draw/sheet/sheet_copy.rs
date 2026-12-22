//! Copy, then insert: a middle insert into a section that an instance inherits from its master or its style (`docs/commands/sheet.md` "Rows a master
//! or a style gives").
//!
//! A sheet holds the rows it inherits by the numbers its master gives them, so the instance first takes its own copy of the rows ([`plan_copy`],
//! [`apply_copy`]): every effective row, a formula copied as its text with its value and unit and not as `F="Inh"` (as a group member's copy of
//! geometry holds it), a dropped row staying dropped. A row whose formula names a shape of the master (`Sheet.<id>!Width`) cannot
//! be copied, and the insert is refused in words. [`mask_leaks`] gives the row at each number the master holds every cell the master's row there
//! holds that it lacks, at its default, so that no cell of the master shows through. The copy costs the cells of its rows, refused past
//! [`MAX_COPIED_CELLS`] before anything is written.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, CellPlace, Document, FormulaSlot, Resolved, Resolver, Row, RowKey, RowShape, Section, SectionKey, SheetRef, cell_names,
    cells_changed, ix_to_row_number,
};
use diacraft_sort::SharedSort as _;

use crate::draw::Problem;
use crate::draw::sheet_rows::{default_cell, plain};

/// The most cells one copy writes. A section holds at most 320,000 rows of at most 4,096 cells, which is more than a drawing can carry; this holds a copy to what a drawing of 30,000
/// shapes of Geometry can.
pub(crate) const MAX_COPIED_CELLS: usize = 2_000_000;

/// What the instance takes of the section, and what it must keep of the master's.
pub(in crate::draw) struct CopyPlan {
    /// The effective rows, each as a row of the sheet's own.
    pub rows: Vec<Row>,
    /// The cells of the section itself the sheet does not hold, to be held.
    pub flags: Vec<(CellName, Cell)>,
    /// By `IX`: the names of the cells the layers that give the section hold in the row at that number, a row a nearer layer deletes not counted.
    pub masks: HashMap<u32, Vec<CellName>>,
    /// The cells the copy writes.
    pub cells: usize,
}

/// The cell the sheet holds of its own for what `found` resolves to: the cell that gives the formula (its text, its unit), with the value (and the error) of the cell that gives the value.
/// `None` for a cell that says nothing.
pub(in crate::draw) fn copied(found: &Resolved<'_>) -> Option<Cell> {
    let source = found.formula.cell.or(found.value.cell)?;
    let mut cell = source.clone();
    if let Some(valued) = found.value.cell {
        cell.value = valued.value.clone();
        cell.error = valued.error.clone();
        if cell.unit.is_none() {
            cell.unit = valued.unit.clone();
        }
    }
    // The cell that gives the formula ends the search for one, so it holds none to inherit; a stray marker is no formula here.
    if matches!(cell.formula, FormulaSlot::Inherit) {
        cell.formula = FormulaSlot::Absent;
    }
    Some(cell)
}

/// The cells the layers that give the section hold, by the `IX` of the row (nearest layer first: a row it deletes is not counted from the layers behind it).
fn layer_masks(others: &[&Arc<Section>], element: &str) -> HashMap<u32, Vec<CellName>> {
    let mut names: HashMap<u32, BTreeSet<CellName>> = HashMap::new();
    let mut blocked: HashSet<RowKey> = HashSet::new();
    for section in others {
        let mut deleted_here: Vec<RowKey> = Vec::new();
        for row in &section.rows {
            let Some(key) = row.key(element) else { continue };
            if blocked.contains(&key) {
                continue;
            }
            if row.del {
                deleted_here.push(key);
            } else if let RowKey::Ix(ix) = key {
                names.entry(ix).or_default().extend(row.cells.keys().cloned());
            }
        }
        blocked.extend(deleted_here);
    }
    names.into_iter().map(|(ix, set)| (ix, set.into_iter().collect())).collect()
}

/// Plans the copy of the section of `sheet` into the sheet: the effective rows `effective`, as given by the layers `others` and the sheet's own rows. `limit` is the most cells it may write.
pub(in crate::draw) fn plan_copy(
    res: &Resolver<'_>,
    sheet: &SheetRef,
    key: &SectionKey,
    effective: &[RowShape],
    others: &[&Arc<Section>],
    spelled: &str,
    limit: usize,
) -> Result<CopyPlan, Problem> {
    let element = key.name.as_str();
    let geometry = element == "Geometry";
    let cells: usize = effective.iter().map(|r| r.cells.len()).sum::<usize>().saturating_add(others.iter().map(|s| s.cells.len()).sum());
    if cells > limit {
        return Err(Problem::failed(format!(
            "copying the {} rows of {spelled} into the shape would write {cells} cells, and a copy is held to {limit}: add the row at the end",
            effective.len()
        )));
    }
    let mut rows = Vec::with_capacity(effective.len());
    for shape in effective {
        let mut row = Row { row_type: shape.row_type.clone(), ..Row::default() };
        match &shape.key {
            RowKey::Ix(ix) => row.ix = Some(*ix),
            RowKey::Name(name) => row.name = Some(Arc::clone(name)),
        }
        for name in &shape.cells {
            let addr = CellAddr { section: Some(key.clone()), row: Some(shape.key.clone()), cell: name.clone() };
            let Some(cell) = res.resolve(sheet, &addr).as_ref().and_then(copied) else { continue };
            if let FormulaSlot::Local(formula) = &cell.formula
                && let Some((_, _, id)) = crate::draw::sheet_refs(&formula.source).first().copied()
            {
                let number = match &shape.key {
                    RowKey::Ix(ix) => ix_to_row_number(geometry, *ix).map_or_else(|| ix.to_string(), |n| n.to_string()),
                    RowKey::Name(name) => name.to_string(),
                };
                return Err(Problem::failed(format!(
                    "row {number} of {spelled} names a shape of the master (Sheet.{id}) in {}: the instance cannot take a copy of it, which would name another shape: add the row at the end",
                    name.as_str()
                )));
            }
            row.cells.insert(name.clone(), cell);
        }
        rows.push(row);
    }
    // The cells of the section itself that the sheet lacks: the layers' own, merged.
    let mut flags: Vec<(CellName, Cell)> = Vec::new();
    let held = res.sheet(sheet).and_then(|s| s.section(key)).map(|s| s.cells.keys().cloned().collect::<HashSet<_>>()).unwrap_or_default();
    let flag_names: BTreeSet<CellName> = others.iter().flat_map(|s| s.cells.keys().cloned()).filter(|n| !held.contains(n)).collect();
    for name in flag_names {
        let addr = CellAddr { section: Some(key.clone()), row: None, cell: name.clone() };
        if let Some(cell) = res.resolve(sheet, &addr).as_ref().and_then(copied) {
            flags.push((name, cell));
        }
    }
    let written = rows.iter().map(|r| r.cells.len()).sum::<usize>() + flags.len();
    Ok(CopyPlan { rows, flags, masks: layer_masks(others, element), cells: written })
}

/// Writes the copy into the sheet's own section (made if the sheet holds none): each effective row replaces the sheet's own row at its number, or is added; the rows the sheet dropped
/// are left as they are.
pub(in crate::draw) fn apply_copy(doc: &mut Document, sheet: &SheetRef, key: &SectionKey, plan: &CopyPlan) -> Result<(), Problem> {
    let mut target = doc.counted_mut(sheet).ok_or_else(|| Problem::failed("the sheet went away"))?;
    let section = target.section_mut(key).map_err(|e| Problem::failed(e.to_string()))?;
    if !plan.flags.is_empty() {
        let before = cell_names(&section.passthrough, &section.cells, CellPlace::Section);
        for (name, cell) in &plan.flags {
            section.cells.insert(name.clone(), cell.clone());
        }
        cells_changed(&mut section.passthrough, &before, &section.cells, CellPlace::Section);
    }
    let element = key.name.as_str();
    let mut at: HashMap<RowKey, usize> = HashMap::new();
    for (place, row) in section.rows.iter().enumerate() {
        if let Some(held) = row.key(element) {
            at.entry(held).or_insert(place);
        }
    }
    let mut added: Vec<Row> = Vec::new();
    for row in &plan.rows {
        let Some(held) = row.key(element) else { continue };
        match at.get(&held).copied().and_then(|place| section.rows.get_mut(place)) {
            Some(slot) => {
                let own = Arc::make_mut(slot);
                own.replace_cells(row.cells.clone());
                own.row_type = row.row_type.clone();
            }
            None => added.push(row.clone()),
        }
    }
    put_in_order(section, added);
    Ok(())
}

/// The key rows are put in order by: the number, and a row with none last.
fn order_of(row: &Row) -> (bool, Option<u32>) {
    (row.ix.is_none(), row.ix)
}

/// Puts `added` among the section's rows in the order of their numbers, after the rows that hold the same number, in one merge of the two lists, and moves the nodes that stood among
/// the section's children with the rows that were there (a node goes on following the row it followed, ahead of the rows put in after it). A section whose rows are not in order (a row
/// a cell write made for an instance goes after the rows it holds, whatever its number) is put in order first (`Section::sort_rows_by_key`), and the nodes follow the rows that change
/// places.
fn put_in_order(section: &mut Section, mut added: Vec<Row>) {
    if added.is_empty() {
        return;
    }
    added.shared_sort_by_key(order_of);
    section.sort_rows_by_key(order_of);
    let old = std::mem::take(&mut *section.rows);
    let old_len = old.len();
    let mut merged: Vec<Arc<Row>> = Vec::with_capacity(old_len.saturating_add(added.len()));
    let mut places: Vec<usize> = Vec::with_capacity(added.len());
    let mut new_rows = added.into_iter().map(Arc::new).peekable();
    for row in old {
        while let Some(next) = new_rows.next_if(|next| order_of(next) < order_of(&row)) {
            places.push(merged.len());
            merged.push(next);
        }
        merged.push(row);
    }
    for next in new_rows {
        places.push(merged.len());
        merged.push(next);
    }
    *section.rows = merged;
    section.passthrough.children_inserted(section.cells.len(), old_len, &places, true);
}

/// After the rows are moved: gives the row at each number the layers hold every cell they hold in the row there that it lacks, as a cell of its own at its default, so that the layers'
/// cell is not read through it.
pub(in crate::draw) fn mask_leaks(doc: &mut Document, sheet: &SheetRef, key: &SectionKey, plan: &CopyPlan) -> Result<(), Problem> {
    let mut target = doc.counted_mut(sheet).ok_or_else(|| Problem::failed("the sheet went away"))?;
    let section = target.section_mut(key).map_err(|e| Problem::failed(e.to_string()))?;
    let element = key.name.as_str();
    for slot in section.rows.iter_mut() {
        if slot.del {
            continue;
        }
        let Some(RowKey::Ix(ix)) = slot.key(element) else { continue };
        let Some(names) = plan.masks.get(&ix) else { continue };
        if names.iter().all(|name| slot.cells.contains_key(name)) {
            continue;
        }
        let own = Arc::make_mut(slot);
        let before = cell_names(&own.passthrough, &own.cells, CellPlace::Row(element));
        for name in names {
            if !own.cells.contains_key(name) {
                own.cells.insert(name.clone(), default_cell(element, name.as_str()).unwrap_or_else(|| plain("0")));
            }
        }
        cells_changed(&mut own.passthrough, &before, &own.cells, CellPlace::Row(element));
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/sheet/sheet_copy/tests.rs"]
mod tests;
