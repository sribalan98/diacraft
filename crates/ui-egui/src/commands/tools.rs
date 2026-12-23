//! The window commands of the drawing tools and of selecting and finding.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use super::{bad, flag, number};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the tool or selection command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn tools_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            "window.find"
            | "tool.pointer"
            | "tool.connector"
            | "tool.text"
            | "tool.vertical_text"
            | "tool.text_block"
            | "tool.rectangle"
            | "tool.ellipse"
            | "tool.line"
            | "tool.freeform"
            | "tool.arc"
            | "tool.pencil"
            | "tool.area_select"
            | "tool.lasso_select"
            | "window.selectByType"
            | "edit.selectByType"
            | "edit.selectRegion"
            | "window.selectPartially"
            | "window.freeformSmoothing"
            | "edit.select"
            | "edit.selectAll" => self.drawing_verdict(),
            _ => return None,
        })
    }

    /// Runs the tool or selection command `id`; `None` for an id of another area.
    pub(super) fn tools_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.find" => self.find_command(p)?,
            "tool.pointer" => self.set_tool(crate::edit::Tool::Pointer),
            "tool.connector" => self.set_tool(crate::edit::Tool::Connector),
            "tool.area_select" => self.set_tool(crate::edit::Tool::AreaSelect),
            "tool.lasso_select" => self.set_tool(crate::edit::Tool::Lasso),
            "window.selectByType" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_select_by_type();
                } else {
                    self.open_select_by_type()?;
                }
            }
            "edit.selectByType" => self.select_by_type_command(p)?,
            "edit.selectRegion" => self.select_region_command(p)?,
            "window.selectPartially" => self.ui.select_partial = flag(id, p, "on")?.unwrap_or(!self.ui.select_partial),
            "tool.text" => self.set_tool(crate::edit::Tool::Text),
            "tool.vertical_text" => self.set_tool(crate::edit::Tool::VerticalText),
            "tool.text_block" => self.set_tool(crate::edit::Tool::TextBlock),
            "tool.rectangle" | "tool.ellipse" | "tool.line" | "tool.freeform" | "tool.arc" | "tool.pencil" => {
                if let Some(pen) = crate::edit::tool_of_command(id) {
                    self.set_tool(crate::edit::Tool::Draw(pen));
                }
            }
            "window.freeformSmoothing" => {
                let smoothing = number(id, p, "smoothing")?;
                let percent = number(id, p, "percent")?;
                match (smoothing, percent) {
                    (Some(_), Some(_)) => return Err(bad(id, "`smoothing` and `percent` name the same setting; give one, not both")),
                    (Some(smoothing), None) => {
                        if !(0.0..=10.0).contains(&smoothing) {
                            return Err(bad(id, "`smoothing` must be a number from 0 to 10"));
                        }
                        self.ui.freeform_smoothing = smoothing / 10.0;
                    }
                    (None, Some(percent)) => {
                        if !(0.0..=100.0).contains(&percent) {
                            return Err(bad(id, "`percent` must be a number from 0 to 100"));
                        }
                        self.ui.freeform_smoothing = percent / 100.0;
                    }
                    (None, None) => {}
                }
            }
            "edit.select" => self.select_by_command(p)?,
            "edit.selectAll" => self.select_all(),
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
