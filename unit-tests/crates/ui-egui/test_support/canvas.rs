//! What the drawing area's tests ask that needs nothing private to a canvas file: where a page point is on the screen and back, and what the last
//! frame drew.

use crate::app::DiacraftApp;
use crate::state::CanvasReport;

impl DiacraftApp {
    /// The point of the current page, in inches, under the screen point `at`, as the last frame drew the view.
    pub fn page_point_at(&self, at: egui::Pos2) -> Option<(f64, f64)> {
        let area = self.ui.canvas_rect?;
        let view = self.ui.views.get(&self.ui.page?)?;
        Some(view.to_page(area, at))
    }

    /// The screen point of the point `p` of the current page, in inches, as the last frame drew the view: the other way from
    /// `DiacraftApp::page_point_at`.
    pub fn screen_point_at(&self, p: (f64, f64)) -> Option<egui::Pos2> {
        let area = self.ui.canvas_rect?;
        let view = self.ui.views.get(&self.ui.page?)?;
        Some(view.to_screen(area, p))
    }

    /// What the drawing area drew in the last frame.
    pub fn canvas_report(&self) -> CanvasReport {
        self.ui.report
    }
}
