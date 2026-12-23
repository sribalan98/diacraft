//! Which window buttons sit at which end of the top bar, outermost last.

use super::WindowButton;

/// Which window buttons sit at which end of the top bar, outermost last. Used only when the app draws the
/// window frame (a desktop that leaves it to the app); otherwise the desktop's own frame has them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowButtons {
    pub left: Vec<WindowButton>,
    pub right: Vec<WindowButton>,
}

impl Default for WindowButtons {
    /// All three, on the right.
    fn default() -> Self {
        WindowButtons { left: Vec::new(), right: vec![WindowButton::Minimize, WindowButton::Maximize, WindowButton::Close] }
    }
}
