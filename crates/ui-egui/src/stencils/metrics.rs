//! The Shapes window's measures, in points.
//!
//! **Two columns.** At 125% display scaling (1.25 pixels to a point) the pane is not the 100% pane scaled by 1.25: its width is 328 px and not
//! 322.5, and the stack of stencil titles stays about 120 physical pixels tall, so it is 96 points there and not 120. At 100% and at every other
//! scale the 100% numbers are used, in points (only the two scales were seen).

/// The scale the second column is for.
const SCALE_125: f32 = 1.25;

const AT_100: Metrics = Metrics { left: 3.0, width: 258.0, search: (245.0, 26.0), title_pitch: 24.0, titles: 120.0, strip: 55.0, heading: 22.0 };

const AT_125: Metrics = Metrics { left: 3.2, width: 262.4, search: (252.0, 25.6), title_pitch: 24.0, titles: 96.0, strip: 53.6, heading: 22.0 };

/// The narrowest the pane is made: one column of tiles.
pub(crate) const MIN_WIDTH: f32 = 120.0;
/// The widest the pane is made, at least the 554 points the reference's pane was seen to reach.
pub(crate) const MAX_WIDTH: f32 = 560.0;

/// The measures of the pane at one scale, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    /// From the window's left edge to the pane's.
    pub left: f32,
    /// The pane's starting width.
    pub width: f32,
    /// The search box; its width follows the pane's, with the same gap at each side.
    pub search: (f32, f32),
    /// From one stencil title row to the next.
    pub title_pitch: f32,
    /// The height the title list starts with.
    pub titles: f32,
    /// The minimised strip's width, from the window's left edge.
    pub strip: f32,
    /// The size of the heading's type, whose ink is about 21 px at 100% and 26 px at 125%.
    pub heading: f32,
}

impl Metrics {
    /// The pane's starting width in a window `screen` points wide: the measured width, and less only where it would take more than a third of a
    /// narrow window.
    pub(crate) fn starting_width(&self, screen: f32) -> f32 {
        self.width.min(screen * 0.34).max(MIN_WIDTH)
    }

    /// The widest the pane is made in a window `screen` points wide: a third of it, or what leaves 600 points beside it where that is more, and
    /// never more than `MAX_WIDTH`. A window 1,160 points wide or more lets it reach that; a narrow window keeps most of itself for the drawing.
    pub fn widest(screen: f32) -> f32 {
        (screen * 0.34).max(screen - 600.0).clamp(MIN_WIDTH, MAX_WIDTH)
    }

    /// The gap at each side of the search box.
    pub(crate) fn search_inset(&self) -> f32 {
        ((self.width - self.search.0) / 2.0).max(0.0)
    }
}

/// The measures for a window of `ppp` pixels to a point.
pub fn at(ppp: f32) -> Metrics {
    if (ppp - SCALE_125).abs() < 0.01 { AT_125 } else { AT_100 }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/metrics/tests.rs"]
mod tests;
