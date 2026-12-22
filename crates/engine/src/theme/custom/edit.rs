//! The phases in which an edit of a custom theme colour set rewrites its master and the formulas that name it.

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, FormulaSlot, Owner, RowKey, SectionKey, ShapeRef, SheetRef, Value, WriteOrigin};
use diacraft_vsdx::CustomColours;

use super::{COLOUR_CELL, COLOUR_ROWS, CustomSet, Use, VARIANT_ROWS, hex, nine, parsed, variants_of};
use crate::draw::Problem;

/// The variant colours that follow a colour that changed.
pub(super) fn rows_to_write(set: &CustomSet, colours: &CustomColours) -> Vec<(&'static str, Rgba)> {
    let (was, now) = (variants_of(&set.colours), variants_of(colours));
    let mut rows: Vec<(&'static str, Rgba)> = COLOUR_ROWS.iter().copied().zip(nine(colours)).collect();
    rows.extend(VARIANT_ROWS.iter().copied().zip(was.into_iter().zip(now)).filter(|(_, (old, new))| old != new).map(|(row, (_, new))| (row, new)));
    rows
}

/// Only a row the master has is written, and a colour that is the same keeps the text the file gave it.
pub(super) fn write_changed_rows(doc: &mut Document, set: &CustomSet, at: usize, rows: Vec<(&'static str, Rgba)>) -> Result<(), Problem> {
    let section = doc
        .masters
        .get(at)
        .and_then(|m| m.shapes.get(0))
        .and_then(|s| s.sheet.section(&SectionKey::new("User", None)))
        .ok_or_else(|| Problem::failed("the set's master has no rows"))?;
    let writes: Vec<CellWrite> = rows
        .into_iter()
        .filter(|(name, colour)| {
            section
                .rows
                .iter()
                .find(|r| r.name.as_deref() == Some(*name))
                .is_some_and(|r| r.cells.get("Value").and_then(|c| c.value.as_ref()).and_then(|v| parsed(v.text())) != Some(*colour))
        })
        .map(|(name, colour)| CellWrite {
            addr: CellAddr::in_row("User", None, RowKey::name(name), "Value"),
            edit: CellEdit::Value(Value::from_text(&hex(colour))),
            origin: WriteOrigin::AutomationForce,
        })
        .collect();
    if !writes.is_empty() {
        doc.write_cells(&SheetRef::Shape(ShapeRef::top(Owner::Master(set.master), 0)), writes)?;
    }
    Ok(())
}

/// The formulas that name the set by its old name name it by the new one.
pub(super) fn rename_formulas(doc: &mut Document, name: &str, old_name_u: Option<Arc<str>>, renamed: bool, uses: Vec<Use>) -> Result<(), Problem> {
    if renamed && let Some(old) = old_name_u {
        let quoted = |text: &str| format!("\"{}\"", text.replace('"', "\"\""));
        let (old, new) = (quoted(&old), quoted(name));
        let mut writes = Vec::new();
        for u in uses {
            let FormulaSlot::Local(f) = &u.cell.formula else { continue };
            if !f.source.contains(&old) {
                continue;
            }
            let mut cell = u.cell.clone();
            cell.formula = FormulaSlot::Local(Arc::new(diacraft_formula::parse(&f.source.replace(&old, &new))));
            let write = CellWrite { addr: CellAddr::direct(COLOUR_CELL), edit: CellEdit::Cell(cell), origin: WriteOrigin::AutomationForce };
            writes.push((u.sheet, write));
        }
        doc.write_batch(writes)?;
    }
    Ok(())
}
