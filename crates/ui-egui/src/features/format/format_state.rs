//! What the window remembers for the formatting controls.

use diacraft_engine::formatting::RangeLook;

use super::FormatView;
use crate::window::font_list::FontList;

/// What the window remembers for the formatting controls.
#[derive(Default)]
pub(crate) struct FormatState {
    pub(super) view: Option<FormatView>,
    /// With nothing selected, what the next shape drawn takes (`DiacraftApp::refresh_next_view`).
    pub(super) next: Option<FormatView>,
    /// The faces the application is finding (`DiacraftApp::with_fonts`): while they are not in hand the window asks for a frame soon, so that the face the Font box
    /// names is read again when they are, with no edit and no change of selection.
    pub(crate) shared: Option<diacraft_engine::measure::SharedFonts>,
    /// What the characters selected in the text box that is open (or the run before its caret) are, and what it was read for.
    pub(super) range: Option<(RangeKey, RangeLook)>,
    /// The machine's font families, found on a thread of their own the first time the Font box opens.
    pub(crate) fonts: FontList,
    /// The pass in which the Font list and the Size list were last drawn: one not drawn for a while has just opened (`ribbon/pickers.rs`).
    pub menu_seen: [u64; 2],
    /// What was typed in the box of the list that is open.
    pub filter: String,
}

/// What the state of a range was read for: the revision, the page, the shape and the range.
type RangeKey = (u64, u64, u32, u32, usize, usize, bool);

impl FormatState {
    /// A drawing replaced the open one: what was read of the old one is not read again.
    pub(crate) fn forget_looks(&mut self) {
        self.view = None;
        self.next = None;
        self.range = None;
    }
}
