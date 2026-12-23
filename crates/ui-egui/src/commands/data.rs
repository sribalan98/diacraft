//! The window commands of the Data tab and the External Data window: shape data, data graphics, linking and refresh.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use super::{bad, flag, number, optional_text, text};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the data command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn data_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            // Quick Import and the Data Selector end in `data.import`, which needs a drawing and nothing else.
            "window.quickImport" | "window.dataSelector" | "window.externalData"
            // Edit Item opens on a data graphic of the drawing, which the command names.
            | "window.dataGraphicItem" => self.drawing_verdict(),
            // The Shape Data dialog sends `shapedata.define` for the one shape selected.
            "window.defineShapeData" => self.define_data_enabled(),
            "window.dataField" => self.command_enabled("data_graphic.field"),
            "window.dataGraphicPosition" => self.data_position_verdict(),
            "window.dataGraphicConfigure" => self.data_configure_verdict(),
            "window.dataGraphicSelect" => self.command_enabled("data_graphic.list"),
            "window.deleteDataGraphic" => self.command_enabled("data_graphic.delete"),
            "window.renameDataGraphic" => self.command_enabled("data_graphic.rename"),
            "window.newDataGraphic" | "window.editDataGraphic" => self.data_graphic_edit_verdict(id),
            "window.addShapeDataSet" => self.command_enabled("shapedata.set_add"),
            "window.deleteShapeDataSet" => self.delete_shape_data_set_verdict(),
            "window.askShapeData" => self.command_enabled("shapedata.set"),
            // Link Data needs a data set, Link to Selected Shapes shapes too, and Unlink from Row a linked shape selected (`features/data/link_wizard.rs`).
            "window.linkData" => self.link_data_enabled(),
            // Refresh All and Refresh Data need a data set, Configure Refresh too, Autolink After Refresh a drawing, and Select Matching Row the engine's `data.resolve` (`features/data/refresh.rs`).
            "window.refreshAll" | "window.refreshData" => self.refresh_enabled(),
            "window.configureRefresh" => self.configure_refresh_enabled(),
            "window.autolinkAfterRefresh" => self.autolink_after_refresh_enabled(),
            "window.selectMatchingRow" => self.select_matching_row_enabled(),
            "window.linkRow" => self.link_row_enabled(),
            "window.unlinkFromRow" => self.unlink_row_enabled(),
            // Arrange by needs a data set with a tab in the External Data window, and Show Linked Row a shape linked to a row (`external_data/`).
            "window.externalDataArrange"
            | "window.showLinkedRow"
            | "window.columnSettings"
            | "window.externalDataSelect"
            | "window.showLinkedShapes"
            | "window.renameDataSet"
            | "window.sourceProperties" => self.external_data_row_verdict(id),
            _ => return None,
        })
    }

    /// Whether `window.deleteShapeDataSet` can run: the drawing has a shape data set.
    fn delete_shape_data_set_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("shapedata.set_delete")?;
        let any = self.session.document().is_some_and(|doc| !doc.shape_data_sets.sets.is_empty());
        if any { Ok(()) } else { Err("the drawing has no shape data sets".to_owned()) }
    }

    /// Runs the command `id` of the data sets: import, the External Data window, linking and refresh; `None` for an id of another area.
    pub(super) fn data_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.quickImport" | "window.dataSelector" => self.data_import_command(id, flag(id, p, "close")?.unwrap_or(false)),
            "window.linkData" => self.link_data_command(p)?,
            "window.refreshAll" => return self.refresh_all_command().map(Some),
            "window.refreshData" => self.refresh_data_command(p)?,
            "window.configureRefresh" => self.configure_refresh_command(p)?,
            "window.autolinkAfterRefresh" => self.autolink_after_refresh_command(p)?,
            "window.selectMatchingRow" => self.select_matching_row_command(p)?,
            "window.linkRow" => return self.link_row_command(p).map(Some),
            "window.unlinkFromRow" => return self.unlink_from_row().map(Some),
            "window.externalData" => self.external_data_command(flag(id, p, "shown")?, optional_text(id, p, "dock")?)?,
            "window.externalDataArrange"
            | "window.showLinkedRow"
            | "window.columnSettings"
            | "window.externalDataSelect"
            | "window.showLinkedShapes"
            | "window.renameDataSet"
            | "window.sourceProperties" => self.external_data_row_command(id, p)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Runs the command `id` of data graphics and shape data; `None` for an id of another area.
    pub(super) fn data_graphic_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.dataGraphicItem" => self.data_graphic_item_command(p)?,
            "window.newDataGraphic" | "window.editDataGraphic" => {
                self.data_graphic_edit_command(id, flag(id, p, "close")?.unwrap_or(false), optional_text(id, p, "name")?)?
            }
            "window.defineShapeData" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_define_shape_data();
                } else if let Some(set) = optional_text(id, p, "set")? {
                    self.open_define_data_set(set)?;
                } else {
                    self.open_define_shape_data()?;
                }
            }
            "window.addShapeDataSet" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_add_data_set();
                } else {
                    self.open_add_data_set();
                }
            }
            "window.deleteShapeDataSet" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_delete_data_set();
                } else {
                    self.ask_delete_data_set(text(id, p, "name")?)?;
                }
            }
            "window.askShapeData" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_ask_data();
                } else {
                    let shape = number(id, p, "id")?
                        .filter(|n| *n >= 0.0 && n.fract() == 0.0 && *n <= f64::from(u32::MAX))
                        .ok_or_else(|| bad(id, "`id` must be a whole number, the shape"))?;
                    let page = match number(id, p, "page")? {
                        Some(n) if n >= 0.0 && n.fract() == 0.0 && n <= f64::from(u32::MAX) => n as u32,
                        Some(_) => return Err(bad(id, "`page` must be a whole number, the id of a page")),
                        None => self.current_page().ok_or_else(|| bad(id, "no document open"))?,
                    };
                    self.ask_for_data(page, shape as u32);
                }
            }
            "window.dataField" => self.data_field_command(optional_text(id, p, "field")?)?,
            "window.dataGraphicPosition" => self.data_position_command(optional_text(id, p, "horizontal")?, optional_text(id, p, "vertical")?)?,
            "window.dataGraphicConfigure" => self.data_configure_command()?,
            "window.dataGraphicSelect" => self.data_graphic_select_command(text(id, p, "name")?)?,
            "window.renameDataGraphic" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_rename_data_graphic();
                } else {
                    self.open_rename_data_graphic(text(id, p, "name")?)?;
                }
            }
            "window.deleteDataGraphic" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_delete_data_graphic();
                } else {
                    self.delete_data_graphic_command(text(id, p, "name")?)?;
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
