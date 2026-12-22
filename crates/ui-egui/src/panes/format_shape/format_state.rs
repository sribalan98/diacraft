//! What the pane remembers: the tab, the sections of the Effects tab that are open, and the colours the Solid fill and Solid line choices start from when the shape has none (the last colour any shape had).

use super::FormatTab;
use crate::panes::effect_sections::Sections;
use crate::panes::section_folds::FillLineFolds;

/// What the pane remembers: the tab, the sections of the Effects tab that are open, and the colours the Solid fill and Solid line choices start from when the shape has none
/// (the last colour any shape had).
#[derive(Debug)]
pub struct FormatState {
    pub tab: FormatTab,
    /// Which sections of the Effects tab are open (`effect_sections.rs`).
    pub(crate) effects: Sections,
    /// Which sections of the Fill & Line tab are open (`section_folds.rs`).
    pub(crate) folds: FillLineFolds,
    pub(super) solid_fill: String,
    pub(super) solid_line: String,
    /// What the pane remembers for its gradient, pattern and transparency controls (`format_fx.rs`).
    pub(crate) fx: crate::features::format_fx::FxState,
}

impl Default for FormatState {
    fn default() -> Self {
        // **Ours** (no specification says what Solid fill starts as): a light blue for a fill and the dark grey a line usually is.
        FormatState {
            tab: FormatTab::FillLine,
            effects: Sections::default(),
            folds: FillLineFolds::default(),
            solid_fill: "#cfe2f3".to_owned(),
            solid_line: "#404040".to_owned(),
            // **Ours** (no specification says what Pattern fill starts as): the first hatch, over white.
            fx: crate::features::format_fx::FxState { stop: 0, live: None, pattern: 2, background: "#ffffff".to_owned() },
        }
    }
}
