//! One sheet of the area.

use std::collections::{HashMap, HashSet};

use diacraft_engine::sheetview::Place;
use egui::Rect;

use super::{BarKey, BarText, ColDrag, EditState, Scroll, Sel, View, rows};

pub struct SheetTab {
    /// The object, by owner and `ID`.
    pub(crate) place: Place,
    /// The title the strip shows, made again when the drawing changes (`Place::title`).
    pub(crate) title: String,
    /// When the tab was last brought forward: the tab used least recently is the one a 33rd sheet takes the place of.
    pub(crate) last_used: u64,
    /// The sections folded to their headers, by name: the tab's own state, not saved.
    pub(crate) collapsed: HashSet<String>,
    /// The sections Show Sections hides, by name.
    pub(crate) hidden: HashSet<String>,
    /// Moves whenever a fold or a hidden section changes, so that the outline is arranged again.
    pub(crate) arrange_version: u64,
    pub(crate) selected: Option<Sel>,
    pub(crate) scroll: Scroll,
    pub(crate) hscroll: f32,
    /// The width the widest table on view wanted in the last frame: whether the horizontal bar is needed.
    pub(crate) content_w: f32,
    /// The selected cell is to be brought on view in the next frame.
    pub(crate) ensure_visible: bool,
    pub(crate) view: Option<View>,
    /// What the bar and the footer say of the selected cell, with what it was worked out for.
    pub(crate) bar: Option<(BarKey, BarText, String)>,
    /// The edit that is open on this tab: the tab's own, so that a tab brought forward keeps its text.
    pub(crate) edit: Option<EditState>,
    /// What the footer says (a commit's words, why a key could not begin an edit), for as long as the selection is the one it was said for.
    pub(crate) note: Option<(Option<Sel>, String)>,
    /// The widths a drag made columns, by section and title: the tab's own state, not saved.
    pub(crate) col_widths: HashMap<(String, String), f32>,
    pub(crate) col_drag: Option<ColDrag>,
    /// How many whole lines fit the list and how wide it is, as the last frame had them: a page key scrolls by these.
    pub(crate) page_lines: u64,
    pub(crate) page_w: f32,
    /// The width the lines are laid out in, as the last frame had it: how many columns of pairs fit.
    pub(crate) view_w: f32,
    /// What the selection is, for the controls of the Sections, Rows and Editing groups, with what it was made for.
    pub(crate) facts: Option<(BarKey, rows::Facts)>,
    /// Where the selected cell was drawn in the last frame.
    pub(crate) sel_rect: Option<Rect>,
}

impl SheetTab {
    pub(super) fn new(place: Place, used: u64) -> SheetTab {
        SheetTab {
            place,
            title: String::new(),
            last_used: used,
            collapsed: HashSet::new(),
            hidden: HashSet::new(),
            arrange_version: 0,
            selected: None,
            scroll: Scroll::default(),
            hscroll: 0.0,
            content_w: 0.0,
            ensure_visible: false,
            view: None,
            bar: None,
            edit: None,
            note: None,
            col_widths: HashMap::new(),
            col_drag: None,
            page_lines: 10,
            page_w: 400.0,
            view_w: 0.0,
            facts: None,
            sel_rect: None,
        }
    }
}
