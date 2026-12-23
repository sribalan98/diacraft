//! The window commands of diagram structures: containers, connection points, swimlanes and org charts.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use super::flag;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the diagram structure command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn diagrams_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            // The containers: one is added anywhere there is a drawing; the rest act on the shapes selected (`features/container.rs`).
            "window.containerAdd" => self.command_enabled("container.add"),
            // Doubling and halving connection points (`edit/connectors/conn_edges.rs`): a command with no action named can run when a doubling or a halving of every edge of the shapes selected can; the
            // controls and the keys ask with their action (`connection_verdict_for`).
            "window.connectionPointsDo" => self.connection_verdict_any(),
            // The swimlanes: the page on view has a structure of lanes (`features/swimlane.rs`).
            "window.swimlaneDo" => self.swimlane_verdict(),
            "window.containerDo" => self.container_verdict(),
            // The Org Chart tab (`features/org.rs`): where there is a chart.
            "window.orgChartDo" => self.command_enabled("orgchart.relayout"),
            // Change Style's check item: where the gallery is (a drawing open, a page with no position too).
            "window.orgChartAutoLayout" => self.command_enabled("orgchart.change_family"),
            _ => return None,
        })
    }

    /// Whether `window.swimlaneDo` can run: the page has swimlanes.
    fn swimlane_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("swimlane.info")?;
        if self.swimlane_present() { Ok(()) } else { Err("the page has no swimlanes".to_owned()) }
    }

    /// Whether `window.containerDo` can run: the drawing takes `container.info` and a shape is selected.
    fn container_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("container.info")?;
        if self.ui.edit.selection().is_empty() { Err("nothing is selected".to_owned()) } else { Ok(()) }
    }

    /// Runs the diagram structure command `id`; `None` for an id of another area.
    pub(super) fn diagrams_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.containerAdd" | "window.containerDo" => self.container_window_command(id, p)?,
            "window.connectionPointsDo" => self.connection_points_window_command(p)?,
            "window.connectionMinGap" => self.connection_min_gap_command(p)?,
            "window.swimlaneDo" => self.swimlane_window_command(id, p)?,
            "window.orgChartDo" => self.org_window_command(p)?,
            // Change Style's Apply Automatic Layouts to Shape Styles: the window's own mark (`features/org.rs`).
            "window.orgChartAutoLayout" => self.ui.org_auto_layout = flag(id, p, "on")?.unwrap_or(!self.ui.org_auto_layout),
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
