//! A row of `Controls`, `Connections` or `Actions` named by its number.
//!
//! The 2002 edition numbers the rows of these three sections, and legacy drawings write them so: `Controls.X2` is the cell `X` of row 2, `Controls.XDyn[2]` the cell `XDyn` of
//! row 2, `Actions.C1` the cell `Checked` of row 1, `Connections.X` the cell `X` of row 1. A row's name is read first (`Controls.X1` is the cell `X` of a row named `X1` where
//! the section has one), and only when no row has the name is the number read. The number is the row's `IX` plus one for a row keyed by `IX`, and its place in the section as the
//! sheet sees it for a row with a name: the master's rows first, then the rows the sheet adds, a deleted row not counted.
//!
//! The reference is found twice: [`numbered_form`] reads what a path says, with no sheet, so that the index of what reads what can list the cell a number may reach; and
//! [`Evaluator::numbered_address`] finds the row with the sheet at hand.

use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellName, RowKey, SECTION_SPELLINGS, SectionKey, SheetRef, cell_info};
use diacraft_formula::{Index, Segment};

use crate::eval::Evaluator;
use crate::eval::references::refs::split_digits;
use crate::rules::{KEY_BYTES, NAME_ENTRY_BYTES};

/// The sections whose rows a reference may number, by their names in the model.
const NUMBERED_SECTIONS: [&str; 3] = ["Control", "Connection", "Actions"];

/// A path read as a cell and a row number: `Controls.X2`, `Controls.XDyn[2]`, `Actions.Action`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Numbered {
    /// The section, by its name in the model.
    pub(crate) section: &'static str,
    /// The cell, by its name in the model: `Actions.C2` is `Checked`.
    pub(crate) cell: CellName,
    /// The row's number, from 1.
    pub(crate) number: u32,
}

impl Numbered {
    /// The cell in any row of the section: where a reader of the cell is listed, since which row a number reaches changes with the rows.
    pub(crate) fn any_row(&self) -> CellAddr {
        CellAddr { section: Some(SectionKey::new(self.section, None)), row: None, cell: self.cell.clone() }
    }

    fn at(&self, row: RowKey) -> CellAddr {
        CellAddr::in_row(self.section, None, row, self.cell.as_str())
    }
}

impl Evaluator<'_, '_> {
    /// The cell a numbered reference names on `sheet`: the row keyed by the `IX` one below the number where there is one, else the row with a name at that place in the section.
    /// Where there is no such row it is the cell of the row of that `IX`, which nothing holds, so that a reader of it is listed under the cell and reads what a missing row gives.
    pub(crate) fn numbered_address(&mut self, sheet: &SheetRef, form: &Numbered) -> CellAddr {
        let at = form.number.saturating_sub(1);
        let section = SectionKey::new(form.section, None);
        let by_ix = RowKey::Ix(at);
        if self.res.row_cell_names(sheet, &section, &by_ix).is_some_and(|cells| !cells.is_empty()) {
            return form.at(by_ix);
        }
        if let Some(order) = self.row_order_of(sheet, &section)
            && let Some(RowKey::Name(name)) = usize::try_from(at).ok().and_then(|place| order.get(place))
        {
            return form.at(RowKey::Name(Arc::clone(name)));
        }
        form.at(by_ix)
    }

    /// The keys of the rows of `section` as `sheet` sees them, in order, listed on first use and kept. Each row is a step and a name's worth of memory, charged before the list is
    /// made; `None` when the charge is refused or the sheet is not there.
    fn row_order_of(&mut self, sheet: &SheetRef, section: &SectionKey) -> Option<Rc<Vec<RowKey>>> {
        let key = (sheet.clone(), section.clone());
        if let Some(known) = self.row_order.get(&key) {
            return Some(Rc::clone(known));
        }
        let rows = self.res.rows_held(sheet, section)? as u64;
        if !self.ctx.take_steps(rows.saturating_add(1)) || !self.ctx.hold_bytes(rows.saturating_mul(NAME_ENTRY_BYTES)) {
            return None;
        }
        let order = Rc::new(self.res.effective_row_keys(sheet, section)?.into_iter().map(|row| row.key).collect::<Vec<_>>());
        if self.ctx.hold_bytes(KEY_BYTES) {
            self.row_order.insert(key, Rc::clone(&order));
        }
        Some(order)
    }
}

/// The name of a numbered section in the model, for a section as a reference spells it (`Controls`) or as the model does (`Control`).
fn numbered_section(spelled: &str) -> Option<&'static str> {
    let element = SECTION_SPELLINGS.iter().find(|(spelling, _)| *spelling == spelled).map_or(spelled, |(_, element)| *element);
    NUMBERED_SECTIONS.iter().copied().find(|numbered| *numbered == element)
}

/// The cell `name` of `section` as the model names it: the catalogue's cell, or for `Actions` the one letter a number follows (`C` is `Checked`, `D` is `Disabled`).
fn cell_named(section: &str, name: &str) -> Option<CellName> {
    match (section, name) {
        ("Actions", "C") => Some(CellName::new("Checked")),
        ("Actions", "D") => Some(CellName::new("Disabled")),
        _ => cell_info(Some(section), name).listed.then(|| CellName::new(name)),
    }
}

/// What a path says of a cell and a row's number, with no sheet to look in: `Some` for a section, a cell of it the catalogue lists and a number from 1 (after the cell, in
/// brackets, or none for row 1); `None` for any other path, a row of 0 and a number that does not fit. The cell is always one of the section's, so a path with another name
/// after the section (a row's name) is not read.
pub(crate) fn numbered_form(path: &[Segment]) -> Option<Numbered> {
    let [section, one] = path else { return None };
    if section.index.is_some() {
        return None;
    }
    let section = numbered_section(&section.name)?;
    let (name, number) = match &one.index {
        Some(Index::Number(n)) => (&*one.name, *n),
        Some(Index::Name(_)) => return None,
        None => match split_digits(&one.name).ok()? {
            (name, Some(n)) => (name, n),
            (name, None) => (name, 1),
        },
    };
    if number == 0 {
        return None;
    }
    Some(Numbered { section, cell: cell_named(section, name)?, number })
}
