//! The window commands of the view: zoom, pan, the page breaks, AutoConnect and the grid and ruler dialogs.

use diacraft_engine::doc::WindowFlags;
use diacraft_engine::{Result, shown};
use serde_json::{Map, Value, json};

use super::{bad, flag, number, text};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the view command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn view_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            "view.zoomIn" | "view.zoomOut" | "view.zoom" | "view.fitPage" | "view.fitWidth" | "window.zoomDialog" | "view.pan" => {
                self.drawing_verdict()
            }
            // The dialog sends `snap.set`, which needs a document.
            "window.snapGlue" => self.command_enabled("snap.set"),
            // The Ruler & Grid dialog sends `page.ruler_grid`, which needs a document ("a drawing page is open").
            "window.rulerGrid" => self.command_enabled("page.ruler_grid"),
            "view.pageBreaks" => self.command_enabled("page_breaks.set"),
            "view.autoConnect" => {
                if !self.ui.enable_autoconnect {
                    Err("AutoConnect is turned off for the program (File, Options, Advanced, Enable AutoConnect)".to_owned())
                } else {
                    self.command_enabled("autoconnect.set")
                }
            }
            _ => return None,
        })
    }

    /// Runs the view command `id`; `None` for an id of another area.
    pub(super) fn view_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "view.zoomIn" => self.zoom_step(true),
            "view.zoomOut" => self.zoom_step(false),
            "view.zoom" => {
                let percent = number(id, p, "percent")?.ok_or_else(|| bad(id, "missing `percent`"))?;
                let (x, y) = (number(id, p, "x")?, number(id, p, "y")?);
                let anchor = match (x, y) {
                    (Some(x), Some(y)) => Some(egui::pos2(x as f32, y as f32)),
                    (None, None) => None,
                    _ => return Err(bad(id, "`x` and `y` go together")),
                };
                self.zoom_to(percent / 100.0, anchor);
            }
            "view.fitPage" => self.fit(false),
            "view.fitWidth" => self.fit(true),
            "window.zoomDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_zoom_dialog();
                } else {
                    self.open_zoom_dialog();
                }
            }
            "window.rulerGrid" => self.ruler_grid_command(id, p)?,
            "view.pan" => {
                let (dx, dy) = (number(id, p, "dx")?.unwrap_or(0.0), number(id, p, "dy")?.unwrap_or(0.0));
                self.with_view(|v, _| v.pan_by(egui::vec2(dx as f32, dy as f32)));
            }
            // The View settings are the drawing's: the box turned is shown, and written into the drawing by `window.settings.set` (`window_settings.rs`).
            "view.grid" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.ui.show_grid);
                self.turn_view_settings(WindowFlags { grid: Some(on), ..WindowFlags::default() });
            }
            "view.rulers" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.ui.show_rulers);
                self.turn_view_settings(WindowFlags { rulers: Some(on), ..WindowFlags::default() });
            }
            "view.guides" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.ui.show_guides);
                self.turn_view_settings(WindowFlags { guides: Some(on), ..WindowFlags::default() });
            }
            "view.connectionPoints" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.ui.show_connection_points);
                self.turn_view_settings(WindowFlags { connection_points: Some(on), ..WindowFlags::default() });
            }
            // The drawing's own box (`autoconnect.set`: a change a save keeps and no undo step) and the program-wide switch over it.
            "view.autoConnect" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.autoconnect_box());
                self.execute("autoconnect.set", &json!({ "on": on }))?;
            }
            "window.enableAutoConnect" => {
                self.ui.enable_autoconnect = flag(id, p, "on")?.unwrap_or(!self.ui.enable_autoconnect);
                self.autoconnect_settings_changed();
            }
            "window.snapGlue" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_snap_dialog();
                } else {
                    let name = text(id, p, "tab")?;
                    let tab = crate::dialogs::snap::SnapTab::from_name(name)
                        .ok_or_else(|| bad(id, format!("no tab `{}`; the tabs are: General, Advanced", shown(name, 32))))?;
                    self.open_snap_dialog(tab)?;
                }
            }
            "view.pageBreaks" => self.window_page_breaks(flag(id, p, "on")?)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
