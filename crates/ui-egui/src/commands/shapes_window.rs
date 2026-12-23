//! The window commands of the Shapes window.

use diacraft_engine::{Result, shown};
use serde_json::{Map, Value};

use super::{bad, flag, optional_text, signed, text};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the Shapes window command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn shapes_window_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            "shapes.insertSelected" => self.insert_selected_enabled(),
            "shapes.moreResults" => self.more_results_enabled(),
            "shapes.copy" => self.copy_masters_enabled(),
            _ => return None,
        })
    }

    /// Runs the Shapes window command `id`; `None` for an id of another area.
    pub(super) fn shapes_window_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.shapes" => self.ui.shapes_collapsed = !flag(id, p, "shown")?.unwrap_or(self.ui.shapes_collapsed),
            "window.stencil" => {
                let which = text(id, p, "stencil")?;
                if !self.show_stencil(which) {
                    let names: Vec<String> = self.stencil_list().iter().map(|s| s.name.clone()).collect();
                    return Err(bad(id, format!("no stencil `{}`; the stencils are: {}", shown(which, 32), names.join(", "))));
                }
            }
            "window.shapeFilter" => self.set_shape_filter(text(id, p, "query")?),
            "shapes.search" => {
                let text = match p.get("text") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(text)) => Some(text.as_str()),
                    Some(_) => return Err(bad(id, "`text` must be text")),
                };
                let mode = match p.get("mode") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(mode)) => Some(mode.as_str()),
                    Some(_) => return Err(bad(id, "`mode` must be text")),
                };
                self.command_search(text, mode)?;
            }
            "shapes.moreResults" => self.command_more_results(text(id, p, "stencil")?)?,
            "shapes.openStencil" => {
                let path = match p.get("path") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(path)) => Some(path.as_str()),
                    Some(_) => return Err(bad(id, "`path` must be text")),
                };
                self.command_open_stencil(path)?;
            }
            "shapes.closeStencil" => self.close_stencil(text(id, p, "id")?)?,
            "shapes.retryStencil" => self.command_retry_stencil(text(id, p, "id")?)?,
            "shapes.moveStencil" => {
                let (to, by) = (signed(id, p, "to")?, signed(id, p, "by")?);
                self.command_move_stencil(text(id, p, "id")?, to, by)?;
            }
            "shapes.insertSelected" => self.command_insert_selected()?,
            "shapes.copy" => self.command_copy_masters(optional_text(id, p, "master")?, optional_text(id, p, "stencil")?)?,
            "window.shapesTips" => {
                let shown = flag(id, p, "shown")?.unwrap_or(!self.shapes_tips());
                self.set_shapes_tips(shown);
            }
            "window.collapseSearch" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.search_collapsed());
                self.set_search_collapsed(on);
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
