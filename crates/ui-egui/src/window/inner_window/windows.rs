//! The windows that can float and the memory of where each stood: the Shapes window and the task panes.

mod floats;

pub use floats::Floats;

use egui::{Rect, Vec2, vec2};

use crate::panes::Pane;
use crate::stencils::metrics::MIN_WIDTH;

/// The narrowest and the lowest a floating pane is made, in points.
const PANE_LEAST: Vec2 = vec2(200.0, 120.0);
/// The lowest a floating Shapes window is made, in points.
const SHAPES_LEAST_HEIGHT: f32 = 200.0;
/// The width and the greatest height of a window that floats before it was ever seen docked.
const DEFAULT_WIDTH: f32 = 280.0;
const MOST_HEIGHT: f32 = 600.0;

/// A window that can float over the drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    /// The Shapes window.
    Shapes,
    /// A task pane.
    Pane(Pane),
}

impl Window {
    /// The word the window's commands and the window state call it.
    pub fn word(self) -> &'static str {
        match self {
            Window::Shapes => "shapes",
            Window::Pane(pane) => pane.word(),
        }
    }

    /// The window's title.
    pub fn title(self) -> &'static str {
        match self {
            Window::Shapes => "Shapes",
            Window::Pane(pane) => pane.title(),
        }
    }

    /// The window that is called `name`, by its word or its title, in any case.
    pub fn from_name(name: &str) -> Option<Window> {
        let name = name.trim();
        if name.eq_ignore_ascii_case("shapes") { Some(Window::Shapes) } else { Pane::from_name(name).map(Window::Pane) }
    }

    /// Whether the window can float. The Help pane lays itself out over dialogs and stays docked.
    pub(crate) fn can_float(self) -> bool {
        !matches!(self, Window::Pane(Pane::Help))
    }

    /// The least size a floating window is made.
    pub fn least(self) -> Vec2 {
        match self {
            Window::Shapes => vec2(MIN_WIDTH, SHAPES_LEAST_HEIGHT),
            Window::Pane(_) => PANE_LEAST,
        }
    }

    /// The size the window floats at when it has never been seen docked or floating: as wide as a dock, and as high as the drawing area `canvas` less a margin, at most
    /// [`MOST_HEIGHT`].
    pub fn default_size(self, canvas: Option<Rect>) -> Vec2 {
        let least = self.least();
        let high = canvas.map_or(MOST_HEIGHT, |c| c.height() - 48.0);
        vec2(DEFAULT_WIDTH.max(least.x), high.min(MOST_HEIGHT).max(least.y))
    }
}
