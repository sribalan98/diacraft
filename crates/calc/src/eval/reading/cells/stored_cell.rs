//! The parts of a resolved cell that every early answer carries.

use std::sync::Arc;

use diacraft_doc::Resolved;

use crate::eval::Evaluator;
use crate::eval::values::value::{CellError, Value};

use super::{CellEval, CellKind, FormulaRun};

/// The parts of a resolved cell that every early answer carries.
pub(super) struct StoredCell {
    pub(super) saved: Option<Value>,
    pub(super) saved_error: Option<CellError>,
    pub(super) found: bool,
    pub(super) saved_value: Option<diacraft_doc::Value>,
    pub(super) saved_unit: Option<Arc<str>>,
    pub(super) typed: bool,
}

impl StoredCell {
    /// The saved value, or the default of the cell's kind when nothing is saved.
    pub(super) fn view(&self, evaluator: &Evaluator<'_, '_>, res: &Resolved<'_>) -> Value {
        self.saved.clone().unwrap_or_else(|| evaluator.default_value(res))
    }

    /// A cell that keeps its saved value as both its raw and viewed value.
    pub(super) fn base(&self, kind: CellKind, view: Value) -> CellEval {
        CellEval {
            kind,
            raw: view.clone(),
            view,
            error: self.saved_error,
            unsupported: None,
            found: self.found,
            saved: self.saved.clone(),
            saved_error: self.saved_error,
            tainted: false,
            stand_in: false,
            must_fail: false,
            no_shadow: false,
            saved_value: self.saved_value.clone(),
            saved_unit: self.saved_unit.clone(),
            default_formula: false,
            typed: self.typed,
            depth_limit_hits: 0,
            setf: Vec::new(),
            setf_over: 0,
        }
    }

    /// A cell whose formula ran: its raw result, and the saved value it leaves to readers when it failed.
    pub(super) fn formula(&self, outcome: FormulaRun, default_formula: bool) -> CellEval {
        let (view, error, unsupported) = match &outcome.raw {
            // A failing formula leaves its last good value to readers: the saved one. With none, the error itself.
            Value::Error(e) => (self.saved.clone().unwrap_or_else(|| outcome.raw.clone()), Some(*e), None),
            Value::Unsupported(name) => (self.saved.clone().unwrap_or_else(|| outcome.raw.clone()), self.saved_error, Some(Arc::clone(name))),
            v => (v.clone(), None, None),
        };
        CellEval {
            kind: CellKind::Formula,
            raw: outcome.raw,
            view,
            error,
            unsupported,
            found: self.found,
            saved: self.saved.clone(),
            saved_error: self.saved_error,
            tainted: outcome.tainted,
            stand_in: outcome.stand_in,
            must_fail: outcome.must_fail,
            no_shadow: outcome.no_shadow,
            saved_value: self.saved_value.clone(),
            saved_unit: self.saved_unit.clone(),
            default_formula,
            typed: self.typed,
            depth_limit_hits: outcome.depth_limit_hits,
            setf: outcome.setf,
            setf_over: outcome.setf_over,
        }
    }
}
