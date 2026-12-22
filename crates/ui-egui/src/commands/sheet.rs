//! The window commands of the ShapeSheet window.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the ShapeSheet command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn sheet_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            // A sheet opens on a drawing, and the rest act on a sheet that is open (`sheet.rs`).
            "window.shapesheet" => self.sheet_open_verdict("{}"),
            "window.sheetTab"
            | "window.sheetClose"
            | "window.sheetDock"
            | "window.sheetView"
            | "window.sheetSections"
            | "window.sheetCollapse"
            | "window.sheetSelect"
            | "window.sheetEdit" => self.sheet_acts_verdict(),
            // The rows, sections and Editing group: what the selection allows, as the ribbon's controls say it (`sheet/rows.rs`).
            "window.sheetInsertRow"
            | "window.sheetDeleteRow"
            | "window.sheetInsertSection"
            | "window.sheetDeleteSection"
            | "window.sheetEditFormula"
            | "window.sheetAddRow" => self.sheet_command_verdict(id),
            _ => return None,
        })
    }

    /// Runs the ShapeSheet command `id`; `None` for an id of another area.
    pub(super) fn sheet_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.shapesheet"
            | "window.sheetTab"
            | "window.sheetClose"
            | "window.sheetDock"
            | "window.sheetView"
            | "window.sheetSections"
            | "window.sheetCollapse"
            | "window.sheetSelect"
            | "window.sheetEdit"
            | "window.sheetInsertRow"
            | "window.sheetDeleteRow"
            | "window.sheetInsertSection"
            | "window.sheetDeleteSection"
            | "window.sheetEditFormula"
            | "window.sheetAddRow" => self.sheet_window_command(id, p)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
