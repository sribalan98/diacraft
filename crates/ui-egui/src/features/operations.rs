//! The Operations menu of the Developer tab: Union, Combine, Fragment, Intersect, Subtract, Join, Trim, Offset and Fit Curve on the
//! shapes selected.
//!
//! The window only sends commands, as `docs/commands/draw.md`, "Shape operations in the window", says: each entry runs one of the window's
//! `operations.*` commands, which sends the engine's `shape.*` command for the shapes selected, on the page they were selected on
//! (`selection_target`). Offset and Fit Curve take a number, from their dialogs (`dialogs/operations.rs`). The order of `ids` is the order the
//! selection is kept in (project rule SHAPEOPS-PRIMARY). An entry is enabled only when the
//! engine says the operation can run on the selection (`DiacraftApp::shape_op_verdict`). Nothing stays selected after any of the
//! nine (SHAPEOPS-ORDER).

mod held;
mod ops_state;

pub(crate) use ops_state::OpsState;

use held::Held;

use diacraft_engine::Result;
use diacraft_engine::draw::{Op, check_shape_ops};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::features::format::SELECTION_ELSEWHERE;

/// The nine operations in the order of the menu.
pub const OPERATIONS: [Op; 9] = [Op::Union, Op::Combine, Op::Fragment, Op::Intersect, Op::Subtract, Op::Join, Op::Trim, Op::Offset, Op::FitCurve];

/// The window command of Update Alignment Box, the last row of the Operations menu (`ShapesObjectUpdateAlignmentBox`).
pub(crate) const UPDATE_ALIGNMENT_BOX: &str = "operations.updateAlignmentBox";

/// What the engine said an operation needs of the shapes: nothing, or in words what is wrong.
type Verdict = std::result::Result<(), String>;

impl DiacraftApp {
    /// Whether `op` can run on the shapes selected, and if not why in the engine's words. `Err("nothing is selected")` is the window's own.
    ///
    /// Kept for the drawing's generation and revision, the page and the shapes selected, so that the engine is asked when one of them changes and not
    /// every frame the ribbon is drawn. The generation is in the key because a file that is opened starts its revision at 1 again, so the revision
    /// alone would find the old drawing's answers in the new one. The check reads the shapes' geometry (13 ms on the worst input the engine's tests
    /// make), and an operation is asked about only when something draws or asks whether it can run: the Operations button asks for the first that
    /// is enabled, the menu for each of the nine.
    pub(crate) fn shape_op_verdict(&self, op: Op) -> Verdict {
        let Some(doc) = self.session.document() else { return Err("no document open".to_owned()) };
        let ids = self.ui.edit.selection();
        let Some(page) = self.ui.edit.selection_page().filter(|_| !ids.is_empty()) else { return Err("nothing is selected".to_owned()) };
        // The shapes selected are of the page the selection was made on, and a run is refused when another page is on view (`selection_target`): the entry
        // is quiet then, as the run would be refused. (A shape's `ID` is the page's own, so another page may hold shapes of the same numbers.)
        if self.ui.page.is_some_and(|shown| shown != page) {
            return Err(SELECTION_ELSEWHERE.to_owned());
        }
        let key = (self.ui.generation, self.session.revision(), page);
        self.ui.shape_ops.answer(key, ids, op, || {
            crate::work::count(|w| w.shape_op_checks += 1);
            check_shape_ops(doc, page, op, ids)
        })
    }

    /// Whether Update Alignment Box can run: shapes are selected, on the page shown (live with one shape or more). The engine says why it leaves one.
    pub(crate) fn alignment_box_verdict(&self) -> Verdict {
        if self.session.document().is_none() {
            return Err("no document open".to_owned());
        }
        let Some(page) = self.ui.edit.selection_page().filter(|_| !self.ui.edit.selection().is_empty()) else {
            return Err("nothing is selected".to_owned());
        };
        if self.ui.page.is_some_and(|shown| shown != page) {
            return Err(SELECTION_ELSEWHERE.to_owned());
        }
        Ok(())
    }

    /// `operations.updateAlignmentBox`: `shape.update_alignment_box` on the shapes selected, which stay selected. What the engine left as it was is said in the status bar.
    pub(crate) fn update_alignment_box(&mut self) -> Result<()> {
        let (page, ids) = self.selection_target(UPDATE_ALIGNMENT_BOX)?;
        let answer = self.execute("shape.update_alignment_box", &json!({"ids": ids, "page": page}))?;
        let left = answer["skipped"].as_array().map(Vec::as_slice).unwrap_or_default();
        if let Some(why) = left.first().and_then(|first| first["why"].as_str()) {
            let more = if left.len() > 1 { format!(" ({} more shapes were left as they are)", left.len() - 1) } else { String::new() };
            self.ui.change_note = Some(format!("{why}{more}"));
        }
        Ok(())
    }

    /// `operations.union` and the other six that take nothing: the engine's command on the shapes selected, in the order they are kept in, on the page they are selected on
    /// (`selection_target` refuses a selection that is not of the page on view). Nothing is selected after it, nor after an Undo of it: the
    /// selection is the window's.
    pub(crate) fn run_shape_op(&mut self, op: Op) -> Result<()> {
        self.run_shape_op_with(op, json!({}))
    }

    /// [`DiacraftApp::run_shape_op`] with the parameters of Offset (`distance`) or of Fit Curve (`tolerance`, `flags`), in the cells' own units: added to the shapes and the page.
    pub(crate) fn run_shape_op_with(&mut self, op: Op, args: serde_json::Value) -> Result<()> {
        let (page, ids) = self.selection_target(command_of(op))?;
        let mut params = args;
        params["ids"] = json!(ids);
        params["page"] = json!(page);
        self.execute(op.id(), &params)?;
        self.select(&[]);
        Ok(())
    }
}

/// The window command that runs `op` on the shapes selected.
pub(crate) const fn command_of(op: Op) -> &'static str {
    match op {
        Op::Union => "operations.union",
        Op::Combine => "operations.combine",
        Op::Fragment => "operations.fragment",
        Op::Intersect => "operations.intersect",
        Op::Subtract => "operations.subtract",
        Op::Join => "operations.join",
        Op::Trim => "operations.trim",
        Op::Offset => "operations.offset",
        Op::FitCurve => "operations.fitCurve",
    }
}

/// The window command that opens the dialog of `op`, for the two that take a number.
pub(crate) const fn dialog_of(op: Op) -> Option<&'static str> {
    match op {
        Op::Offset => Some("operations.offsetDialog"),
        Op::FitCurve => Some("operations.fitCurveDialog"),
        Op::Union | Op::Combine | Op::Fragment | Op::Intersect | Op::Subtract | Op::Join | Op::Trim => None,
    }
}

/// The operation whose verdict says whether the window command `id` can run: the command that runs it, or the one that opens its dialog (a dialog opens when the operation
/// could run on the selection, and OK is then refused or not by the engine's words).
pub(crate) fn op_of_enabled_command(id: &str) -> Option<Op> {
    OPERATIONS.into_iter().find(|op| command_of(*op) == id || dialog_of(*op) == Some(id))
}
