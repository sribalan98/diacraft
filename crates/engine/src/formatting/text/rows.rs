//! The rows of a section a shape resolves to, found once for a command and held by `IX`; and the rows the root style adds for a shape with no style link, which the renderer reads in their place.

use super::super::runs::{Kind, rows_named};
use diacraft_doc::{Cell, CellName, EffectiveRow, FormulaSlot, Resolver, RowKey, SectionKey, SheetRef, TextPart};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// The rows of a section a shape resolves to, found once for a command and held by `IX`; and the rows the root style adds for a shape with no
/// style link, which the renderer reads in their place.
pub(super) struct Rows<'d> {
    pub(super) own: HashMap<u32, EffectiveRow<'d>>,
    pub(super) root: HashMap<u32, EffectiveRow<'d>>,
}

impl<'d> Rows<'d> {
    pub(super) fn new(res: &Resolver<'d>, sheet: &SheetRef, kind: Kind) -> Rows<'d> {
        let key = SectionKey::new(kind.section(), None);
        let by_ix = |at: &SheetRef| -> HashMap<u32, EffectiveRow<'d>> {
            let rows = res.effective_rows(at, &key).unwrap_or_default();
            rows.into_iter().filter_map(|row| if let RowKey::Ix(ix) = row.key { Some((ix, row)) } else { None }).collect()
        };
        let root = if matches!(sheet, SheetRef::Shape(_)) { by_ix(&SheetRef::Style(0)) } else { HashMap::new() };
        Rows { own: by_ix(sheet), root }
    }

    /// The first `IX` above every row of the section the shape resolves, and every row the text names.
    pub(super) fn next_free(&self, parts: &[TextPart], kind: Kind) -> u32 {
        let named = rows_named(parts, kind).into_iter().max().unwrap_or(0);
        let held = self.own.keys().chain(self.root.keys()).copied().max().unwrap_or(0);
        named.max(held).saturating_add(1)
    }

    /// The cells the row `ix` resolves to, as local cells: the formulas as written and the values saved.
    pub(super) fn copy(&self, ix: u32) -> BTreeMap<CellName, Cell> {
        let mut out: BTreeMap<CellName, Cell> = BTreeMap::new();
        for row in [self.own.get(&ix), self.root.get(&ix)].into_iter().flatten() {
            for (name, found) in &row.cells {
                if out.contains_key(name) {
                    continue;
                }
                let formula = found.formula.cell.map_or(FormulaSlot::Absent, |c| match &c.formula {
                    FormulaSlot::Local(f) => FormulaSlot::Local(Arc::clone(f)),
                    FormulaSlot::NoFormula => FormulaSlot::NoFormula,
                    FormulaSlot::Absent | FormulaSlot::Inherit => FormulaSlot::Absent,
                });
                let value = found.value.cell.and_then(|c| c.value.clone());
                if value.is_none() && formula == FormulaSlot::Absent {
                    continue;
                }
                let unit = found.formula.cell.and_then(|c| c.unit.clone()).or_else(|| found.value.cell.and_then(|c| c.unit.clone()));
                out.insert(name.clone(), Cell { formula, value, unit, ..Cell::default() });
            }
        }
        out
    }
}
