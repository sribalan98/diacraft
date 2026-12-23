//! What is read of a shape before it is written: its cells of its own, the cells it keeps from before a family, and whether it wears one.

use super::KEPT_PREFIX;
use super::STYLE_ROW;
use super::kept_name;
use super::user_addr;
use super::user_text;
use diacraft_doc::Cell;
use diacraft_doc::CellAddr;
use diacraft_doc::FormulaSlot;
use diacraft_doc::Lookup;
use diacraft_doc::Shape;
use diacraft_doc::ShapeRef;
use diacraft_doc::SheetRef;
use diacraft_doc::Value;
use std::collections::HashMap;

/// What is read of a shape before it is written: its cells of its own, the cells it keeps from before a family, and whether it wears one.
pub(super) struct Reading<'a> {
    pub(super) id: u32,
    /// What a refusal calls the shape: `shape 7`, or `shape 9 (a member of position 7)`.
    pub(super) name: String,
    pub(super) shape: &'a Shape,
    pub(super) sheet: SheetRef,
    pub(super) styled: bool,
    pub(super) kept: HashMap<String, Cell>,
}

impl<'a> Reading<'a> {
    pub(super) fn of(shape: &'a Shape, at: &ShapeRef) -> Reading<'a> {
        let styled = user_text(shape, STYLE_ROW).is_some_and(|id| !id.is_empty());
        let mut kept = HashMap::new();
        for section in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "User") {
            for row in section.rows.iter().filter(|r| !r.del) {
                let Some(name) = row.name.as_deref().filter(|n| n.starts_with(KEPT_PREFIX)) else { continue };
                if let Some(cell) = row.cells.get("Value") {
                    kept.entry(name.to_owned()).or_insert_with(|| cell.clone());
                }
            }
        }
        Reading { id: shape.id, name: format!("shape {}", shape.id), shape, sheet: SheetRef::Shape(at.clone()), styled, kept }
    }

    /// A member of the position `position`: its refusals name the position ((5)).
    pub(super) fn of_member(shape: &'a Shape, at: &ShapeRef, position: u32) -> Reading<'a> {
        Reading { name: format!("shape {} (a member of position {position})", shape.id), ..Reading::of(shape, at) }
    }

    /// The number of a user cell of the shape's own.
    pub(super) fn number(&self, row: &str) -> Option<f64> {
        match self.shape.sheet.lookup(&user_addr(row)) {
            Lookup::Found(cell) => cell.value.as_ref().and_then(Value::number),
            _ => None,
        }
    }

    /// The width or height a card had before a family gave it another: the kept cell's number, else the master's.
    pub(super) fn size_before(&self, addr: &CellAddr, master: Option<&Shape>) -> Option<f64> {
        let kept = self.kept.get(&kept_name(addr)).and_then(|c| c.value.as_ref().and_then(Value::number));
        kept.or_else(|| master.and_then(|m| m.sheet.cell(addr.cell.as_str())).and_then(|c| c.value.as_ref().and_then(Value::number)))
    }

    /// The cell of the shape's own at `addr` (not one it inherits).
    pub(super) fn own(&self, addr: &CellAddr) -> Option<&'a Cell> {
        match self.shape.sheet.lookup(addr) {
            Lookup::Found(cell) if !matches!(cell.formula, FormulaSlot::Inherit) => Some(cell),
            _ => None,
        }
    }
}
