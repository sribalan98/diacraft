//! Following the calls a write meets: the cell that takes a value in place of the one aimed at.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Resolver, SheetRef, direct_cell_spelling};
use diacraft_formula::Formula;
use diacraft_units::Unit;

use super::commit::{Redirect, redirect};
use crate::eval::{EvalCtx, Evaluator};
use crate::rules::MAX_SETATREF_CHAIN;

/// Where a write goes when the formula of the cell is a `SETATREF` call.
#[derive(Clone, Debug, PartialEq)]
pub enum SetatrefTarget {
    /// The formula is no `SETATREF`: the value goes to the cell itself.
    Not,
    /// The call, or one it leads to, names no cell that is there: the value has nowhere to go, and the formula stays.
    Nowhere,
    /// The cell at the end of the calls.
    Cell(SheetRef, CellAddr),
}

/// The end of a chain of calls from a cell.
pub(super) struct End {
    pub(super) sheet: SheetRef,
    pub(super) addr: CellAddr,
    /// The formula of the `BOUND` call the last cell holds, and the unit its cell shows.
    pub(super) bound: Option<(Arc<Formula>, Unit)>,
    /// Whether a `SETATREF` call was followed.
    followed: bool,
    /// Whether a `SETATREF` call names no cell.
    lost: bool,
}

/// Follows up to `MAX_SETATREF_CHAIN` `SETATREF` calls from the cell at `addr`.
pub(super) fn follow(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> End {
    let mut end = End { sheet: sheet.clone(), addr: addr.clone(), bound: None, followed: false, lost: false };
    for _ in 0..MAX_SETATREF_CHAIN {
        let step = {
            let mut ctx = EvalCtx::default();
            let mut ev = Evaluator::new(doc, &mut ctx);
            redirect(&mut ev, &end.sheet, &end.addr)
        };
        match step {
            Redirect::Bound(formula, unit) => {
                end.bound = Some((formula, unit));
                break;
            }
            Redirect::Target(sheet, addr) => {
                end.sheet = sheet;
                end.addr = addr;
                end.followed = true;
            }
            Redirect::Unlocated => {
                end.lost = true;
                break;
            }
            Redirect::Plain => break,
        }
    }
    end
}

/// Where a value written to the cell at `addr` of `sheet` goes when its formula is a `SETATREF` call, followed as [`super::commit::write_value`] follows it. For a caller that writes a
/// whole cell (a value that is a text, or money) and keeps the formula.
pub fn setatref_target(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> SetatrefTarget {
    let end = follow(doc, sheet, addr);
    if end.lost {
        SetatrefTarget::Nowhere
    } else if !end.followed {
        SetatrefTarget::Not
    } else if names_a_cell(doc, &end.sheet, &end.addr) {
        SetatrefTarget::Cell(end.sheet, end.addr)
    } else {
        SetatrefTarget::Nowhere
    }
}

/// Whether `addr` is a cell of `sheet`: a row that is there, a cell the catalogue lists directly under a sheet, or one a sheet holds or inherits. A write to another name would make a cell.
fn names_a_cell(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> bool {
    let res = Resolver::new(doc);
    match (&addr.section, &addr.row) {
        (Some(section), Some(row)) => res.row_cell_names(sheet, section, row).is_some_and(|cells| !cells.is_empty()),
        (None, _) if direct_cell_spelling(addr.cell.as_str()).is_some() => true,
        _ => res.resolve(sheet, addr).is_some_and(|found| found.formula.cell.is_some() || found.value.cell.is_some()),
    }
}
