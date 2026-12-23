//! The context one formula runs in.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Rebind, SheetRef};

use crate::eval::values::value::Value;

/// The context one formula runs in.
#[derive(Clone, Debug)]
pub(crate) struct Env {
    /// The reference context: the sheet a call or reference is read on. The inheritor, or the sheet a
    /// qualifier named.
    pub sheet: SheetRef,
    /// Set when the formula was found on a master: how `Sheet.<id>` names the inheritor's own shapes.
    pub rebind: Option<Rebind>,
    /// How many strings read as formulas this one is inside (`rules::MAX_STRING_FORMULA_DEPTH`).
    pub string_depth: usize,
    /// How many `EVALCELL`, `EVALTEXT` and the like this one is inside (`rules::MAX_NESTED_EVALUATIONS`).
    pub nested: usize,
    /// The names an `EVALCELL` bound for `ARG`.
    pub bindings: Option<Arc<Vec<(String, Value)>>>,
    /// The cell whose formula runs, for the few functions that read their host (`THEMEVAL()` with no argument).
    pub cell: Option<CellAddr>,
}

impl Env {
    pub(crate) fn new(sheet: SheetRef, rebind: Option<Rebind>) -> Env {
        Env { sheet, rebind, string_depth: 0, nested: 0, bindings: None, cell: None }
    }

    /// The same context on another sheet: what a qualifier makes.
    pub(crate) fn on(&self, sheet: SheetRef) -> Env {
        Env { sheet, rebind: None, string_depth: self.string_depth, nested: self.nested, bindings: self.bindings.clone(), cell: self.cell.clone() }
    }
}
