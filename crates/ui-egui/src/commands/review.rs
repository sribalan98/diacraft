//! The window commands of the Review reports: shape reports and the comparison of drawings.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the review command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn review_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            "window.shapeReports" | "window.compareDrawings" => self.drawing_verdict(),
            _ => return None,
        })
    }

    /// Runs the review command `id`; `None` for an id of another area.
    pub(super) fn review_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.shapeReports" => self.shape_reports_command(id, p)?,
            "window.compareDrawings" => self.compare_command(id, p)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
