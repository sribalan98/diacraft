//! What the settings say of the tips, as every tip reads them.

use super::ScreenTipStyle;

/// What the settings say of the tips, as every tip reads them.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rules {
    pub(super) style: ScreenTipStyle,
    pub(super) other: bool,
    pub(super) shapes: bool,
    /// A dialog is open: it has the window, and no tip of what lies under it shows.
    pub(super) modal: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules { style: ScreenTipStyle::Descriptions, other: true, shapes: true, modal: false }
    }
}
