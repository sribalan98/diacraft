//! What one frame of the drawing area knows about where things are.

use egui::{Pos2, Rect};

use crate::canvas::page_drawing::PageSettings;
use crate::canvas::view::View;
use crate::edit::geom::P;

/// What one frame of the drawing area knows about where things are.
#[derive(Clone, Copy)]
pub struct Cx {
    pub area: Rect,
    pub view: View,
    pub page: u32,
    pub settings: PageSettings,
}

impl Cx {
    /// The point of the page, in inches, under a screen point.
    pub fn page_at(&self, at: Pos2) -> P {
        self.view.to_page(self.area, at)
    }

    /// The screen point of a point of the page.
    pub(crate) fn screen_at(&self, p: P) -> Pos2 {
        self.view.to_screen(self.area, p)
    }

    /// `points` screen points as inches of the page at this zoom.
    pub fn reach(&self, points: f32) -> f64 {
        f64::from(points) / self.view.scale()
    }
}
