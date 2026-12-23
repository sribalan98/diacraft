//! Several views of one drawing in the window: the set of views, the one in front, and the commands that open, show and close them.
//!
//! The view in front keeps its state where the window always had it, in the seven fields of [`UiState`](crate::state::UiState) that [`ParkedView`] repeats (the page and the zoom of each page, the
//! drawing area, the page tab last scrolled to, what the last frame drew, the picture and the editing state). Every other view is parked in a `ParkedView`, and making a view
//! active swaps the two, so that nothing that reads the active view has to know there is more than one (`switch.rs`). The tool, the Format Painter and what the pages are read
//! with belong to the window and move to the view that comes to the front ([`crate::edit::EditState::hand_over`]). The drawing, its undo steps and the View tab's boxes are
//! every view's.

mod menu;
mod names;
mod parked_view;
mod switch;
mod tabs;

pub(crate) use parked_view::ParkedView;

use std::sync::Arc;

use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::canvas::picture::{PictureSource, Pictures};
use crate::canvas::view::View;

/// The most views one drawing has.
pub(crate) const MOST_VIEWS: usize = 8;

/// The most pixels the images of the views that are not shown hold together: 24 million, 96 MB. The view hidden longest loses its image first.
const HIDDEN_PIXELS: u64 = 24_000_000;

/// What a close of the drawing's only view says.
pub(crate) const ONLY_VIEW: &str = "This is the drawing's only window, and it stays open.";

/// A view in the set.
struct Entry {
    id: ViewId,
    /// The number after the colon in its name, the lowest none of the drawing's views had when it opened.
    number: u32,
    /// Its state while it is not in front; `None` for the view in front, whose state is the window's.
    parked: Option<Box<ParkedView>>,
    /// When it went to the back, by the count of [`DrawingViews::stamp`]: the one hidden longest loses its image first.
    hidden_at: u64,
}

/// The views of the drawing the window shows. There is always at least one, with no drawing open too.
pub(crate) struct DrawingViews {
    /// The views in the order they were opened.
    entries: Vec<Entry>,
    /// The ids from the back to the front: the last is the view in front.
    stack: Vec<ViewId>,
    next_id: ViewId,
    stamp: u64,
    /// Where the drawers of every view's pictures come from.
    source: Arc<PictureSource>,
    /// The tab last brought into view in the row of view tabs (`tabs.rs`).
    scrolled_to: Option<ViewId>,
}

/// Which view: counted from 1 in the run, and never given to a second view.
pub(crate) type ViewId = u32;

impl DrawingViews {
    /// One view, in front, with pictures drawn on worker threads in the machine's faces until the window is given another source.
    pub(crate) fn new() -> DrawingViews {
        DrawingViews {
            entries: vec![Entry { id: 1, number: 1, parked: None, hidden_at: 0 }],
            stack: vec![1],
            next_id: 2,
            stamp: 0,
            source: Arc::new(PictureSource::system()),
            scrolled_to: None,
        }
    }

    /// Gives the views the source their pictures' drawers come from.
    pub(crate) fn set_source(&mut self, source: Arc<PictureSource>) {
        self.source = source;
    }

    /// How many views there are.
    pub(crate) fn count(&self) -> usize {
        self.entries.len()
    }

    /// Whether the drawing has several views, so that each is named with a number and the row of tabs shows.
    pub(crate) fn several(&self) -> bool {
        self.entries.len() > 1
    }

    /// The view in front.
    pub(crate) fn active(&self) -> ViewId {
        self.stack.last().copied().unwrap_or(1)
    }

    /// The ids in the order the views were opened.
    pub(crate) fn ids(&self) -> impl Iterator<Item = ViewId> + '_ {
        self.entries.iter().map(|e| e.id)
    }

    /// Whether a view has this id.
    pub(crate) fn contains(&self, id: ViewId) -> bool {
        self.entries.iter().any(|e| e.id == id)
    }

    /// The number a view has after the colon of its name.
    pub(crate) fn number(&self, id: ViewId) -> Option<u32> {
        self.entries.iter().find(|e| e.id == id).map(|e| e.number)
    }

    /// Adds a view whose state is `parked`, at the back, with the lowest number free. → its id, or `None` when the drawing has the most views.
    fn add(&mut self, parked: ParkedView) -> Option<ViewId> {
        if self.entries.len() >= MOST_VIEWS {
            return None;
        }
        let taken: Vec<u32> = self.entries.iter().map(|e| e.number).collect();
        let number = names::lowest_free_number(&taken)?;
        let id = self.next_id;
        self.next_id = self.next_id.checked_add(1)?;
        self.entries.push(Entry { id, number, parked: Some(Box::new(parked)), hidden_at: 0 });
        self.stack.insert(0, id);
        Some(id)
    }

    /// Takes the view out of the set. → its entry.
    fn remove(&mut self, id: ViewId) -> Option<Entry> {
        let at = self.entries.iter().position(|e| e.id == id)?;
        self.stack.retain(|s| *s != id);
        Some(self.entries.remove(at))
    }

    /// The view to show after `id` going the way `forward` says, in the order the views were opened, wrapping round.
    fn ring(&self, id: ViewId, forward: bool) -> Option<ViewId> {
        let at = self.entries.iter().position(|e| e.id == id)?;
        let to = switch::ring_step(self.entries.len(), at, forward);
        self.entries.get(to).map(|e| e.id)
    }

    /// The view that was in front before the one in front, if there is one: the view that comes to the front when the active one closes.
    fn behind(&self) -> Option<ViewId> {
        let last = self.stack.len().checked_sub(2)?;
        self.stack.get(last).copied()
    }

    /// Lets go of the images of the views that are not shown until together they hold at most [`HIDDEN_PIXELS`] pixels: the view hidden longest loses its image first.
    fn trim_hidden_images(&mut self) {
        let hidden: Vec<(usize, u64, u64)> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(at, e)| e.parked.as_ref().map(|parked| (at, e.hidden_at, parked.pictures.image_pixels())))
            .collect();
        let held: Vec<(u64, u64)> = hidden.iter().map(|(_, at, pixels)| (*at, *pixels)).collect();
        for place in images_to_drop(&held, HIDDEN_PIXELS) {
            let parked = hidden.get(place).and_then(|(at, ..)| self.entries.get_mut(*at)).and_then(|e| e.parked.as_mut());
            if let Some(parked) = parked {
                parked.pictures.drop_image();
            }
        }
    }

    /// Whether a view that is not in front has a view of its own of `page`: one that does not follow Fit, and so shows the page the way it was when the page grew.
    pub(crate) fn holds_view_of(&self, page: u32) -> bool {
        self.entries.iter().filter_map(|e| e.parked.as_ref()).any(|parked| parked.views.get(&page).is_some_and(|view| !view.fitted))
    }

    /// Moves the middle of the views that are not in front by `(dx, dy)` paper inches on `page`, which grew on its left or bottom and carried the drawing with it.
    pub(crate) fn carry_views_of(&mut self, page: u32, (dx, dy): (f64, f64)) {
        for parked in self.entries.iter_mut().filter_map(|e| e.parked.as_mut()) {
            if let Some(view) = parked.views.get_mut(&page) {
                view.center = (view.center.0 + dx, view.center.1 + dy);
            }
        }
    }

    /// The view of `page` that a view not in front keeps, to be changed in place.
    pub(crate) fn parked_view_mut(&mut self, id: ViewId, page: u32) -> Option<&mut View> {
        self.entries.iter_mut().find(|e| e.id == id)?.parked.as_mut()?.views.get_mut(&page)
    }

    /// Closes every view but the one in front, which is the only one of the drawing that replaces the old one, and numbers it 1 again.
    pub(crate) fn close_all_but_active(&mut self) {
        let active = self.active();
        self.entries.retain(|e| e.id == active);
        self.stack.retain(|s| *s == active);
        if let Some(entry) = self.entries.first_mut() {
            entry.number = 1;
        }
        self.scrolled_to = None;
    }
}

impl DiacraftApp {
    /// The name the view `id` shows: the drawing's name, and with several views a colon and the view's number, with the star of a drawing that has changes that are not
    /// saved (`plan.vsdx:2`). `None` for a view that is not there.
    pub(crate) fn view_title(&self, id: ViewId) -> Option<String> {
        self.view_title_parts(id).map(|(name, suffix)| format!("{name}{suffix}"))
    }

    /// The name of the view `id` in two parts: the drawing's name with the star of a drawing that has changes that are not saved, and the colon and number after it (nothing
    /// while the drawing has one view). A name that is too long for its room is cut in the first part and never through the second.
    pub(crate) fn view_title_parts(&self, id: ViewId) -> Option<(String, String)> {
        let number = self.ui.drawing_views.number(id)?;
        let star = if self.is_dirty() || self.has_unsent_text() { "*" } else { "" };
        Some((format!("{star}{}", self.display_name()), names::suffix(number, self.ui.drawing_views.several())))
    }

    /// The name of the view `id` in a menu: the title without the star, which the tabs and the program window's title carry.
    pub(crate) fn view_name(&self, id: ViewId) -> Option<String> {
        let number = self.ui.drawing_views.number(id)?;
        Some(format!("{}{}", self.display_name(), names::suffix(number, self.ui.drawing_views.several())))
    }

    /// The view of `page` that the window `id` keeps, in front or not, to be changed in place.
    pub(crate) fn saved_page_view(&mut self, id: ViewId, page: u32) -> Option<&mut View> {
        if id == self.ui.drawing_views.active() { self.ui.views.get_mut(&page) } else { self.ui.drawing_views.parked_view_mut(id, page) }
    }

    /// The name of the view in front for the program window's title: the title of the view, or the drawing's name as it has been with one view.
    pub(crate) fn active_view_title(&self) -> String {
        self.view_title(self.ui.drawing_views.active()).unwrap_or_else(|| self.display_name())
    }

    /// The window's `views` for `window.state`: the arrangement, the view in front and each view with its name, page, zoom and, if it is shown, its place.
    pub(crate) fn views_state(&self) -> Value {
        let views = &self.ui.drawing_views;
        let active = views.active();
        let list: Vec<Value> = views
            .entries
            .iter()
            .map(|entry| {
                let shown = entry.id == active;
                let (page, zoom, rect) = match &entry.parked {
                    Some(parked) => (parked.page, self.parked_zoom(parked), None),
                    None => (self.ui.page, self.shown_view().map(|(view, _)| view.zoom), self.ui.canvas_rect),
                };
                json!({
                    "view": entry.id,
                    "title": self.view_title(entry.id),
                    "number": entry.number,
                    "document": "drawing",
                    "page": page,
                    "zoomPercent": zoom.map(|z| (z * 1000.0).round() / 10.0),
                    "shown": shown,
                    "rect": rect.map(|r| json!([r.min.x, r.min.y, r.width(), r.height()])),
                })
            })
            .collect();
        json!({"arrangement": "tabs", "active": active, "list": list})
    }

    /// The zoom a view that is not in front shows its page at, as the frame after this one draws it: its own view of the page, or, for a view made by Fit, the page fitted to the
    /// drawing area as it is now (`shown_view` does the same for the view in front). Every view of the tabs has the same area.
    fn parked_zoom(&self, parked: &ParkedView) -> Option<f64> {
        let page = parked.page?;
        let size = self.page_settings_now(page).map(|settings| settings.size)?;
        let view = match parked.views.get(&page) {
            Some(view) if !view.fitted => *view,
            _ => View::fit_page(self.ui.canvas_rect?, size),
        };
        Some(view.zoom)
    }

    /// Whether the command `id` of the views can run now, and if not why.
    pub(crate) fn view_command_enabled(&self, id: &str) -> Result<(), String> {
        if self.session().document().is_none() {
            return Err("no document open".to_owned());
        }
        let count = self.ui.drawing_views.count();
        match id {
            "window.newView" if count >= MOST_VIEWS => Err(too_many()),
            "window.nextView" | "window.previousView" if count < 2 => Err("the drawing has one window".to_owned()),
            "window.closeView" if count < 2 => Err(ONLY_VIEW.to_owned()),
            _ => Ok(()),
        }
    }

    /// Gives the pictures of every view the drawers `source` makes: the view in front now, and the views opened later.
    pub(crate) fn set_picture_source(&mut self, source: PictureSource) {
        let source = Arc::new(source);
        self.ui.pictures = Pictures::from_source(Arc::clone(&source));
        self.ui.drawing_views.set_source(source);
    }

    /// Another drawing replaced the one the window showed: every view but the one in front is closed.
    pub(crate) fn close_other_views(&mut self) {
        self.ui.drawing_views.close_all_but_active();
    }
}

impl Default for DrawingViews {
    fn default() -> DrawingViews {
        DrawingViews::new()
    }
}

/// Which of the images of the views that are not shown to let go of, so that the rest hold at most `budget` pixels together: `hidden` is, for each view, when it went to the back
/// (a count that grows) and the pixels its image holds. The image of the view hidden longest goes first, and then the next, until the rest fit. → the places in `hidden` of the images
/// to let go, oldest first.
fn images_to_drop(hidden: &[(u64, u64)], budget: u64) -> Vec<usize> {
    // 128 bits hold the sum of any number of 64-bit counts the window can have (at most `MOST_VIEWS` views), so the sum never wraps and never saturates.
    let mut total = hidden.iter().fold(0_u128, |sum, (_, pixels)| sum.saturating_add(u128::from(*pixels)));
    let mut oldest_first: Vec<usize> = (0..hidden.len()).collect();
    oldest_first.sort_by_key(|place| hidden.get(*place).map_or(0, |(at, _)| *at));
    let mut dropped = Vec::new();
    for place in oldest_first {
        if total <= u128::from(budget) {
            break;
        }
        total = total.saturating_sub(u128::from(hidden.get(place).map_or(0, |(_, pixels)| *pixels)));
        dropped.push(place);
    }
    dropped
}

/// What the commands say when they refuse.
pub(crate) fn too_many() -> String {
    format!("{MOST_VIEWS} windows of this drawing are open, and that is the most: close one first.")
}

/// What `window.showView` and `window.closeView` say of a view that is not there.
pub(crate) fn no_such_view(id: u64) -> String {
    format!("No window {id} is open: the window's state lists them under views.")
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/drawing_views/tests.rs"]
mod tests;
