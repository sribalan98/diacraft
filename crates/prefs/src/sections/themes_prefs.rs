//! `[themes]`: how the person works with themes.

use serde::{Deserialize, Serialize};

/// `[themes]`: how the person works with themes. It is not part of a drawing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemesPrefs {
    /// Apply Theme to New Shapes: a new shape on a page with a theme takes it (on).
    pub apply_to_new_shapes: bool,
}

impl Default for ThemesPrefs {
    fn default() -> Self {
        ThemesPrefs { apply_to_new_shapes: true }
    }
}
