//! The Shapes window: the heading, the search box, More Shapes, the stack of stencil titles, a divider and the
//! masters of the stencil on view as tiles that show only the shape, with the name in a tooltip. Stencils and master geometry come from the
//! engine. The window changes the drawing only through commands.
//!
//! **Where the pane stands** is in `float` (docked, floating, minimised); the title rows in `titles`; the menus in `menus`; the keyboard in
//! `keys`. A click selects a master and places nothing: a drag places one, and Ctrl+Enter inserts the selected ones (-16
//! and -35).

mod filter;
mod float;
mod keys;
mod menus;
mod scrollbar;
mod tiles;
mod titles;

pub use keys::{Drawn, KeyboardMenu, Part};

use egui::{Align2, CornerRadius, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};
use serde_json::json;

use std::sync::Arc;

use diacraft_engine::stencil::Units;
use diacraft_engine::stencil::store::{self, LoadState};

use crate::app::DiacraftApp;
use crate::edit::geom::P;
use crate::help::ScreenTips as _;
use crate::stencils::metrics::Metrics;
use crate::stencils::selection::{Grid, Selection};
use crate::stencils::{self, Art, Kind, MasterInfo, Scratch, StencilInfo, stack};
use crate::window::icon_image;
use crate::window::icons;
use crate::window::inner_window::{FloatAsk, Window};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, paint_button_bg};

const FILTER_CHARS: usize = 128;
const FILTER_SCAN_CHARS: usize = 4_096;

/// The height of the heading's row.
const HEADER: f32 = 36.0;
const PAD: f32 = 12.0;
const GUTTER: f32 = 8.0;
/// The side of a master's tile in points.
const TILE_SIDE: f32 = 72.0;
const TILE_GAP: f32 = 6.0;
/// The share of a tile's side its picture takes (a 43-point figure in the 72-point card), so the picture keeps its place in the card at any side.
const FIGURE_SHARE: f32 = 0.6;
/// The results a heading of the search results shows at first; one press of More results shows every match.
const SHOWN_AT_FIRST: usize = 4;
/// What stands under a heading of the search results that holds more than it shows.
const MORE_RESULTS: &str = "More results...";
/// The height of its row.
const MORE_ROW: f32 = 22.0;

/// What a command is told when it works on the selected masters and none is.
const NO_MASTER_SELECTED: &str = "no master is selected in the Shapes window";

/// What an empty Quick Shapes group says.
const QUICK_HINT: &str = "Drop Quick Shapes here";

/// What the pane remembers of its own look and keyboard.
#[derive(Debug, Default)]
pub struct PaneState {
    /// The masters selected in the gallery.
    pub selection: Selection,
    /// The height the person made the title list; `None`: the scale's own.
    pub titles_height: Option<f32>,
    /// The height the title list had in the last frame.
    pub titles_shown: f32,
    /// The list's height and the pointer's when a drag of the divider began.
    pub divider_grab: Option<(f32, f32)>,
    /// The id of the stencil whose title row is being dragged.
    pub title_drag: Option<String>,
    /// A title row to bring into view in the next frame.
    pub reveal_title: Option<String>,
    /// A tile to bring into view in the next frame.
    pub reveal_tile: Option<String>,
    /// A More results to bring into view in the next frame, by its stencil's id.
    pub reveal_more: Option<String>,
    /// A tile that takes the keyboard in the next frame: the first one a press of More results showed, where its row went with the press.
    pub focus_tile: Option<String>,
    /// Where the scroll bars asked the title list and the gallery to scroll in the next frame.
    pub titles_jump: Option<f32>,
    pub gallery_jump: Option<f32>,
    /// The menu Shift+F10 asked for.
    pub keyboard_menu: Option<KeyboardMenu>,
    /// The parts that can take the keyboard, as the last frame drew them, in order.
    pub parts: Vec<Drawn>,
    /// The tiles' places, for the arrows.
    pub grid: Grid,
    /// The tile the keyboard was last on.
    pub roving: Option<String>,
    /// What had the keyboard in the pane in the last frame.
    pub focus: Option<String>,
    /// The part that had the keyboard at the start of the frame.
    pub held_focus: Option<egui::Id>,
    /// The pane's menu was just opened by the keyboard: its first item takes the focus.
    pub focus_pane_menu: bool,
    /// Show Shapes window ScreenTips is off, where the window has no settings to keep it in.
    pub tips_off: bool,
}

/// A run of masters in the gallery.
#[derive(Debug)]
pub(crate) struct Section<'a> {
    /// The name of the stencil the masters are in, where the gallery gathers several.
    pub heading: Option<&'a str>,
    /// What an empty Quick Shapes group says.
    pub hint: Option<&'static str>,
    pub masters: Vec<&'a MasterInfo>,
    /// A divider stands above it: it follows the Quick Shapes group.
    pub divider: bool,
    /// The masters are the stencil's Quick Shapes.
    pub quick: bool,
    /// The id of the stencil whose search results More results shows more of: a heading that holds more than it shows.
    pub more: Option<&'a str>,
}

/// What asking for the figure of a master found: the figure, that there is none to be had, or that it cannot be had yet.
enum Figured {
    Made(stencils::Figure),
    CannotBe,
    Later,
}

/// Normalize before insertion and layout, so control characters never consume the filter's budget.
/// The API uses the same normalizer; other text fields and their input events are untouched.
struct ShapeFilterBuffer<'a>(&'a mut String);

impl DiacraftApp {
    /// The Shapes window as it stands: the strip, the floating window or the docked pane.
    pub(crate) fn shapes_window(&mut self, ui: &mut Ui, t: Tokens) {
        let pane = &mut self.ui.stencils.pane;
        pane.held_focus = ui.ctx().memory(|m| m.focused()).filter(|id| pane.parts.iter().any(|d| &d.id == id));
        pane.parts.clear();
        pane.grid = Grid::default();
        pane.focus = None;
        if self.ui.shapes_collapsed {
            self.shapes_strip(ui, &t);
        } else if self.ui.panes.floats.is_floating(Window::Shapes) {
            let ctx = ui.ctx().clone();
            self.shapes_floating(&ctx, &t);
        } else {
            self.shapes_docked(ui, &t);
        }
    }

    /// The pane from the top, in `pane`: the heading, the search box, More Shapes, the titles, the divider and the masters.
    fn pane_body(&mut self, ui: &mut Ui, t: &Tokens, m: &Metrics, pane: Rect) {
        ui.spacing_mut().item_spacing.y = 0.0;
        self.note("shapes.pane", pane, true);
        self.pane_header(ui, t, m, pane);
        let width = ui.available_width();
        self.stencil_filter(ui, t, m, width);
        let stencils = self.stencil_list();
        self.more_shapes_row(ui, t, &stencils);
        // Choosing or closing a stencil may have changed the list in this pass.
        let stencils = self.stencil_list();
        // While a search is on, its results take the place of the title list and of the open stencil's tiles:
        // no title row of any stencil, none of the results either, and no divider to move; Stop search brings the list back as it was. The box and More Shapes above stay.
        if self.ui.stencils.search.is_none() {
            self.title_list(ui, t, m, &stencils);
            self.titles_divider(ui, t, m);
        }
        let stencils = self.stencil_list();
        let current = self.current_stencil_index();
        let selected = stencils.get(current);
        // Quick Shapes can remain as a virtual title after the last real stencil closes. Search results still have their own gallery.
        let empty_quick = selected.is_none_or(|stencil| stencil.kind == Kind::Quick && stencil.masters.is_empty());
        if empty_quick && self.session.document().is_some() && !stencils.iter().any(|stencil| stencil.kind == Kind::Normal) {
            gallery_message(ui, width, "Open a stencil from More Shapes.", t);
            self.illustration(ui, crate::Asset::NoStencils, 96.0, t);
        } else if let Some(stencil) = selected {
            let width = ui.available_width();
            self.master_tiles(ui, t, width, stencil);
        }
    }

    /// The heading **Shapes**, the largest words of the pane, which a drag floats, with the arrow that minimises the pane at its right.
    fn pane_header(&mut self, ui: &mut Ui, t: &Tokens, m: &Metrics, pane: Rect) {
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEADER), Sense::hover());
        let arrow = Rect::from_center_size(pos2(head.right() - 17.0, head.center().y), vec2(22.0, 22.0));
        let title = Rect::from_min_max(head.min, pos2((arrow.left() - 2.0).max(head.left()), head.bottom()));
        let handle = ui.interact(title, ui.scope_id().with("shapes_title"), Sense::CLICK | Sense::DRAG);
        handle.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Shapes window heading"));
        ui.painter().with_clip_rect(title.intersect(ui.clip_rect())).text(
            pos2(head.left() + PAD, head.center().y),
            Align2::LEFT_CENTER,
            "Shapes",
            theme::font_strong(m.heading),
            t.text,
        );
        self.note("shapes.title", title, true);
        self.title_gesture(ui, &handle, Window::Shapes, pane);
        self.shapes_pane_menu(&handle, t);
        let resp = ui.interact(arrow, ui.scope_id().with("shapes_collapse"), Sense::click());
        widgets::name_button(&resp, true, "Minimize the Shapes window");
        paint_button_bg(ui, arrow, &resp, true, false, t, 4);
        paint_chevron(ui, arrow.center(), true, t.text);
        self.note("shapes.collapse", arrow, true);
        self.pane_focusable(ui, &resp, Part::Collapse);
        if resp.screen_tip("Minimize the Shapes window").clicked() {
            self.ui.shapes_collapsed = true;
            self.ui.panes.floats.dock(Window::Shapes);
        }
    }

    /// Alt+Space opens the same pane menu from the heading or the minimised strip.
    fn shapes_pane_menu(&mut self, anchor: &egui::Response, t: &Tokens) {
        let mut float = None;
        egui::Popup::from_response(anchor)
            .id(keys::pane_menu_id())
            .kind(egui::PopupKind::Menu)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .open_memory(None)
            .show(|ui| float = self.pane_menu_rows(ui, t));
        if let Some(float) = float {
            egui::Popup::close_all(&anchor.ctx);
            if float {
                self.float_window(Window::Shapes, FloatAsk::default());
            } else {
                self.dock_window(Window::Shapes);
            }
        }
    }

    /// The **More Shapes** row, with its arrow: a menu of the categories and the stencil commands.
    fn more_shapes_row(&mut self, ui: &mut Ui, t: &Tokens, stencils: &[StencilInfo]) {
        let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
        let r = area.shrink2(vec2(4.0, 1.0));
        let enabled = !stencils.is_empty() || !self.ui.stencils.available.is_empty() || self.ui.stencils.picker.is_some() || self.has_file_host();
        let resp = ui.interact(r, ui.scope_id().with("shapes_more"), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_button(&resp, enabled, "More Shapes");
        paint_button_bg(ui, r, &resp, enabled, false, t, 6);
        let colour = widgets::label_colour(t, enabled);
        ui.painter().text(pos2(r.left() + 8.0, r.center().y), Align2::LEFT_CENTER, "More Shapes", theme::font(size::LABEL), colour);
        menus::chevron_right(ui.painter(), pos2(r.right() - 12.0, r.center().y), 3.5, colour);
        self.note("shapes.more", r, enabled);
        self.pane_focusable(ui, &resp, Part::More);
        if !enabled {
            return;
        }
        let available = Arc::clone(&self.ui.stencils.available);
        let mut chosen = None;
        let shown = egui::Popup::menu(&resp)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| chosen = self.more_menu(ui, t, stencils, &available));
        self.after_more_menu(ui.ctx(), shown.is_some(), chosen);
    }

    /// Whether the magnifier's place holds **Stop search**: while a search is on. The results are then the only view (no other stencil can be on view beside
    /// them, [`DiacraftApp::stencil_list`]), so the box has no cross of its own and the magnifier is the way out.
    fn offers_stop_search(&mut self) -> bool {
        self.stencil_list();
        self.ui.stencils.search.is_some()
    }

    /// The search box: the prompt **Search shapes**, an arrow that does nothing
    /// yet and a magnifier at its right, a cross that clears the words. **Typing narrows the masters of the stencil on view by name** (the filter),
    /// **and Enter or the magnifier searches every stencil** (`shapes.search`): the results are the stencil `search`, each
    /// stencil's matches under its name. **While the results are on view the magnifier is Stop search**, which takes them away, and the box has no
    /// cross of its own. Clearing the words clears the search.
    fn stencil_filter(&mut self, ui: &mut Ui, t: &Tokens, m: &Metrics, width: f32) {
        let stop = self.offers_stop_search();
        let tall = m.search.1;
        let (area, _) = ui.allocate_exact_size(vec2(width, tall + 6.0), Sense::hover());
        let inset = m.search_inset().min(width * 0.25);
        let r = Rect::from_min_max(pos2(area.left() + inset, area.top()), pos2(area.right() - inset, area.top() + tall));
        let id = ui.scope_id().with("shape_filter");
        let mut query = self.ui.stencils.filter.clone();
        let has_query = !query.is_empty();
        ui.painter().rect(r, 5.0, t.input_fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
        let magnifier = Rect::from_center_size(pos2(r.right() - 12.0, r.center().y), vec2(20.0, tall - 4.0));
        let arrow = Rect::from_min_max(pos2(magnifier.left() - 14.0, magnifier.top()), pos2(magnifier.left(), magnifier.bottom()));
        let clear = Rect::from_center_size(pos2(arrow.left() - 9.0, r.center().y), vec2(18.0, tall - 4.0));
        let cross = has_query && !stop;
        let text_end = if cross { clear.left() } else { arrow.left() } - 2.0;
        let text_rect = r.shrink2(vec2(7.0, 2.0)).with_max_x(text_end.max(r.left() + 8.0));
        let state = filter::FilterState { stop, has_query, r, id, magnifier, arrow, clear, cross, text_rect };
        let response = self.filter_field(ui, t, &state, &mut query);
        let (enter, cleared) = self.filter_enter_and_clear(ui, t, &state, &response);
        if cleared {
            query.clear();
        }
        self.filter_search_controls(ui, t, &state, enter, &query);
    }

    /// The cross that empties the search box `field`. → whether it was pressed.
    fn clear_filter(&mut self, ui: &mut Ui, t: &Tokens, field: egui::Id, r: Rect) -> bool {
        let response = ui.interact(r, field.with("clear"), Sense::CLICK);
        widgets::name_button(&response, true, "Clear shape filter");
        paint_button_bg(ui, r, &response, true, false, t, 4);
        paint_cross(ui, r.center(), 3.0, t.text_dim);
        self.note("shapes.filter.clear", r, true);
        let pressed = response.screen_tip("Clear shape filter").clicked();
        if pressed {
            ui.memory_mut(|m| m.request_focus(field));
        }
        pressed
    }

    /// Only matching actual masters are laid out. Geometry is read only for tiles in view. **A stencil's gallery is its Quick Shapes above a thin divider and the rest below it**
    /// And the Quick Shapes stencil and the search results are one run of tiles for each stencil their masters are in, under its name. A run of
    /// the search results shows its first four, with More results under them where it holds more.
    fn master_tiles(&mut self, ui: &mut Ui, t: &Tokens, width: f32, stencil: &StencilInfo) {
        // A stencil whose file is on its way, or could not be had, shows its title and no tile: there is nothing to drag.
        if self.waiting_for_stencil_file(ui, t, width, stencil) {
            return;
        }
        // The results are not narrowed by name: they matched on words of the names and of the search words.
        let gallery = self.gallery_layout(ui, width, stencil);
        // Where the gallery's rows begin: how far it is scrolled.
        self.show_gallery(ui, t, width, stencil, gallery);
    }

    /// **More results...** under a heading of the search results that holds more than it shows: a press shows every match of the heading
    /// (`shapes.moreResults`). It takes the keyboard, and Enter or Space presses it. `stencil` is the id of the heading's stencil.
    fn more_results_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, inset: f32, stencil: &str) {
        let (area, _) = ui.allocate_exact_size(vec2(width, MORE_ROW + PAD), Sense::hover());
        let words = ui.painter().layout_no_wrap(MORE_RESULTS.to_owned(), theme::font(size::LABEL), t.accent);
        let left = area.left() + (inset - 4.0).max(0.0);
        let wide = (words.size().x + 8.0).min((area.right() - left).max(0.0));
        let r = Rect::from_min_size(pos2(left, area.top()), vec2(wide, MORE_ROW));
        let response = ui.interact(r, ui.scope_id().with(("more_results", stencil)), Sense::click());
        widgets::name_button(&response, true, MORE_RESULTS);
        paint_button_bg(ui, r, &response, true, false, t, 4);
        let at = pos2(r.left() + 4.0, r.center().y - words.size().y / 2.0);
        ui.painter().with_clip_rect(r.intersect(ui.clip_rect())).galley(at, words, t.accent);
        self.note(format!("shapes.moreResults.{stencil}"), r, true);
        if self.ui.stencils.pane.reveal_more.as_deref() == Some(stencil) {
            self.ui.stencils.pane.reveal_more = None;
            ui.scroll_to_rect_animation(r, None, egui::style::ScrollAnimation::none());
        }
        self.pane_focusable(ui, &response, Part::Results(stencil.to_owned()));
        let had_keyboard = response.has_focus();
        if response.screen_tip("Show more shapes of this stencil").clicked() {
            let first_new = self.first_hidden_result(stencil);
            if let Err(e) = self.execute("shapes.moreResults", &json!({ "stencil": stencil })) {
                self.set_notice(&e.to_string());
            } else if had_keyboard && self.first_hidden_result(stencil).is_none() {
                // The row goes with the press: the keyboard moves to the first shape it showed.
                self.ui.stencils.pane.roving.clone_from(&first_new);
                self.ui.stencils.pane.reveal_tile.clone_from(&first_new);
                self.ui.stencils.pane.focus_tile = first_new;
            }
            ui.ctx().request_repaint();
        }
    }

    /// The key of the first result of the stencil `stencil` that its heading does not show; `None` when it shows them all.
    fn first_hidden_result(&self, stencil: &str) -> Option<String> {
        let found = self.ui.stencils.search.as_ref()?;
        let mut under = found.stencil.masters.iter().filter(|m| m.home.as_ref().is_some_and(|h| h.id == stencil));
        under.nth(shown_of(usize::MAX, found.more.get(stencil).copied().unwrap_or(0))).map(MasterInfo::key)
    }

    /// Whether `shapes.moreResults` can run now: a search is shown. Which heading has more to show is the command's to say.
    pub(crate) fn more_results_enabled(&self) -> std::result::Result<(), String> {
        if self.ui.stencils.search.is_some() { Ok(()) } else { Err("no search results are shown".to_owned()) }
    }

    /// The `shapes.moreResults` command: the heading of the stencil `stencil` in the search results shows every match of it. A new search
    /// starts every heading at four again.
    pub(crate) fn command_more_results(&mut self, stencil: &str) -> diacraft_engine::Result<()> {
        let refused = |msg: String| diacraft_engine::EngineError::BadParams { cmd: "shapes.moreResults".to_owned(), msg };
        let Some(found) = self.ui.stencils.search.as_mut() else { return Err(refused("no search results are shown".to_owned())) };
        let held = found.stencil.masters.iter().filter(|m| m.home.as_ref().is_some_and(|h| h.id == stencil)).count();
        if held == 0 {
            return Err(refused(format!("no search results are under a stencil `{}`", diacraft_engine::shown(stencil, 64))));
        }
        let presses = found.more.get(stencil).copied().unwrap_or(0);
        if shown_of(held, presses) >= held {
            return Err(refused(format!("every search result of the stencil `{}` is shown", diacraft_engine::shown(stencil, 64))));
        }
        found.more.insert(stencil.to_owned(), presses.saturating_add(1));
        Ok(())
    }

    /// Where the file of the stencil on view stands: a built-in stencil of the engine (not the gathered Quick Shapes and search results, and not a file a person opened) whose file the browser
    /// fetches. A stencil that needs none, and every stencil of a window that reads its files itself, is ready. One nobody has asked for is asked for now.
    fn stencil_file_of_pane(&self, stencil: &StencilInfo) -> LoadState {
        if stencil.kind != Kind::Normal || !stencil.builtin {
            return LoadState::Ready;
        }
        self.stencil_file_state(&stencil.id)
    }

    /// What the gallery says of a stencil whose file is on its way, or could not be had: **Loading…** where its tiles will be; or the failure in one sentence, with **Try Again**,
    /// which asks for the file once more, and **Close**, which takes the stencil away.
    fn waiting_gallery(&mut self, ui: &mut Ui, t: &Tokens, width: f32, stencil: &StencilInfo, file: &LoadState) {
        ui.add_space(PAD);
        match file {
            LoadState::Failed(failure) => {
                gallery_message(ui, width, &failure.to_string(), t);
                self.note("shapes.failed", ui.min_rect(), true);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_space(PAD);
                    let again = ui.button("Try Again");
                    again.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Try Again"));
                    self.note("shapes.tryAgain", again.rect, true);
                    if again.clicked() {
                        let _ = self.execute("shapes.retryStencil", &json!({ "id": stencil.id }));
                        ui.ctx().request_repaint();
                    }
                    let close = ui.button("Close");
                    // The accessible name says which stencil, as the title bar's own Close is told apart from it.
                    close.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Close {}", stencil.name)));
                    self.note("shapes.failedClose", close.rect, true);
                    if close.clicked() {
                        let _ = self.execute("shapes.closeStencil", &json!({ "id": stencil.id }));
                    }
                });
            }
            _ => {
                gallery_message(ui, width, "Loading…", t);
                self.note("shapes.loading", ui.min_rect(), true);
            }
        }
    }

    /// What the gallery says when it has no tile to show.
    fn empty_gallery(&mut self, ui: &mut Ui, t: &Tokens, width: f32, stencil: &StencilInfo, notes: &[String]) {
        let message = match (stencil.kind, stencil.masters.is_empty()) {
            (Kind::Search, _) => "No matches",
            (Kind::Quick, true) => "No Quick Shapes yet",
            (_, true) => "This stencil has no shapes.",
            (..) => "No matching shapes",
        };
        gallery_message(ui, width, message, t);
        self.note("shapes.empty", ui.min_rect(), false);
        let advice = match (stencil.kind, stencil.masters.is_empty()) {
            (Kind::Search, _) => Some("Try fewer words, or the other spelling of one."),
            (Kind::Quick, true) => Some("Add a shape with its right-click menu."),
            (_, false) => Some("Try another name in this stencil."),
            _ => None,
        };
        for words in advice.into_iter().chain(notes.iter().map(String::as_str)) {
            ui.add_space(6.0);
            gallery_message(ui, width, words, t);
        }
        match (stencil.kind, stencil.masters.is_empty()) {
            (Kind::Quick, true) => self.illustration(ui, crate::Asset::EmptyQuickShapes, 96.0, t),
            (Kind::Search, _) | (_, false) => self.illustration(ui, crate::Asset::EmptySearch, 96.0, t),
            _ => {}
        }
    }

    /// One column of the masters of the stencil on view, `side` points square, in the minimised strip.
    fn strip_tiles(&mut self, ui: &mut Ui, t: &Tokens, side: f32) {
        let stencils = self.stencil_list();
        let current = self.current_stencil_index();
        let Some(stencil) = stencils.get(current) else { return };
        let names = name_counts(&stencil.masters);
        // The strip has no group to drop a master across.
        self.ui.stencils.zones = None;
        // A stencil whose file is on its way, or could not be had, has no tile to show; the pane says why.
        if self.stencil_file_of_pane(stencil) != LoadState::Ready {
            return;
        }
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("shapes_strip_masters")
            .auto_shrink([false, false])
            .min_scrolled_height(0.0)
            .max_height(ui.available_height().max(0.0))
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
        if let Some(offset) = self.ui.stencils.pane.gallery_jump.take() {
            scroll = scroll.vertical_scroll_offset(offset);
        }
        let mut rows_top = ui.cursor().top();
        let area_top = rows_top;
        let shown = scroll.show(ui, |ui| {
            rows_top = ui.cursor().top();
            ui.spacing_mut().item_spacing.y = 0.0;
            for (at, master) in stencil.masters.iter().enumerate() {
                self.ui.stencils.pane.grid.row([master.key()]);
                let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), side + TILE_GAP), Sense::hover());
                let r = Rect::from_center_size(pos2(area.center().x, area.top() + side / 2.0), vec2(side, side));
                let unique = names.get(master.name.as_str()) == Some(&1);
                self.master_tile(ui, t, r, master, unique, at < stencil.quick);
            }
        });
        self.ui.touch.gallery_offset = (area_top - rows_top).max(0.0);
        self.note("shapes.strip.gallery", shown.inner_rect, true);
    }

    /// One tile. `quick`: it is in its stencil's Quick Shapes group (the part above the divider). **A click selects it** (with Ctrl or Shift, into
    /// the selection) and places nothing; a primary drag selects it alone and places it; a right click opens its menu.
    fn master_tile(&mut self, ui: &mut Ui, t: &Tokens, r: Rect, master: &MasterInfo, unique_name: bool, quick: bool) {
        // Expensive master/bitmap artwork is read only for the uniform cards in view.
        let art = if r.intersects(ui.clip_rect()) { self.art_of(ui.ctx(), master) } else { Art::Box(master.width, master.height) };
        let enabled = self.session.document().is_some();
        let key = master.key();
        let resp = ui.interact(r, ui.scope_id().with(("master", &key)), if enabled { Sense::click_and_drag() } else { Sense::hover() });
        if enabled && self.ui.stencils.pane.focus_tile.as_deref() == Some(key.as_str()) {
            self.ui.stencils.pane.focus_tile = None;
            resp.request_focus();
        }
        let selected = self.ui.stencils.pane.selection.contains(&key);
        resp.widget_info(|| WidgetInfo::selected(Role::Button, enabled, selected, &master.name));
        let dragging = resp.drag_started() || self.tile_drag_key().as_deref() == Some(key.as_str());
        if enabled && resp.clicked() {
            let held = ui.input(|i| i.modifiers);
            self.ui.stencils.pane.selection.click(&key, held.command || held.ctrl, held.shift);
            self.ui.stencils.pane.roving = Some(key.clone());
            resp.request_focus();
        }
        if enabled && resp.drag_started_by(egui::PointerButton::Primary) {
            self.ui.stencils.pane.selection.only(&key);
            self.ui.stencils.pane.roving = Some(key.clone());
        }
        let selected = self.ui.stencils.pane.selection.contains(&key);
        let painter = ui.painter();
        // A finger that rests on the tile shows it pressed: its touch is the window's and no pointer press.
        let finger_down = self.ui.touch.pressed_tile() == Some(key.as_str());
        let fill = if dragging {
            t.accent_soft
        } else if enabled && (finger_down || resp.is_pointer_button_down_on()) {
            t.pressed
        } else if selected {
            t.accent_soft
        } else if enabled && resp.hovered() {
            t.hover
        } else {
            t.panel_header_fill
        };
        painter.rect_filled(r, menus::ROUND, fill);
        if selected {
            painter.rect_stroke(r, menus::ROUND, Stroke::new(1.0, t.accent), StrokeKind::Inside);
        }
        if enabled && (dragging || resp.has_focus()) {
            painter.rect_stroke(r.shrink(2.0), CornerRadius::same(4), Stroke::new(1.5, t.accent), StrokeKind::Inside);
        }
        let preview_side = r.width() * FIGURE_SHARE;
        let figure = Rect::from_center_size(r.center(), vec2(preview_side, preview_side));
        paint_art(&painter.with_clip_rect(r.intersect(ui.clip_rect())), figure, &art, t, enabled);
        // One inspection alias per tile keeps the full 2,048-master catalogue inside the UI report budget.
        // Names are retained for compatibility; duplicate names use the stable master key instead.
        self.note(if unique_name { format!("shapes.tile.{}", master.name) } else { format!("shapes.tileId.{key}") }, r, enabled);
        if self.ui.stencils.pane.reveal_tile.as_deref() == Some(key.as_str()) {
            self.ui.stencils.pane.reveal_tile = None;
            ui.scroll_to_rect_animation(r, None, egui::style::ScrollAnimation::none());
        }
        if enabled {
            self.ui.touch.tile_drawn(ui.ctx().cumulative_pass_nr(), r.intersect(ui.clip_rect()), ui.layer_id(), &key);
            self.pane_focusable(ui, &resp, Part::Tile(key.clone()));
            self.tile_input(ui, &resp, master);
            self.tile_menu(&resp, master, quick);
        }
        if let Some(prompt) = &master.prompt {
            let prompt = prompt.clone();
            ui.ctx().accesskit_node_builder(resp.id, move |node| node.set_description(prompt));
        }
        if self.shapes_tips() {
            resp.shapes_tip(&master.name);
        }
    }

    /// The right-click menu of a tile: **Copy** (`shapes.copy`), and **Add to Quick Shapes** for a master below the divider or **Remove from Quick Shapes** for one above it
    /// (`stencil.add_quick`, `stencil.remove_quick`). A master of the search results is in the group of the stencil it was found in.
    fn tile_menu(&mut self, tile: &egui::Response, master: &MasterInfo, quick: bool) {
        let t = Tokens::get(&tile.ctx);
        let stencil = master.home.as_ref().map(|h| h.id.clone()).or_else(|| self.current_stencil());
        let Some(stencil) = stencil else { return };
        let mut chosen = None;
        self.shapes_context_menu(tile).show(|ui| {
            // In the results a master may or may not be one of its stencil's Quick Shapes: the stencil's own list says.
            let in_group = quick || self.is_quick_shape(&stencil, &master.id);
            chosen = self.master_menu(ui, &t, in_group);
        });
        let Some(chosen) = chosen else { return };
        egui::Popup::close_all(&tile.ctx);
        let done = match chosen {
            // Every selected master where the tile is one of them, else the tile's own master alone (provisional); the selection stays.
            menus::MasterChoice::Copy => {
                let one = if self.ui.stencils.pane.selection.contains(&master.key()) { json!({}) } else { copy_entry(master) };
                self.execute("shapes.copy", &one)
            }
            menus::MasterChoice::Quick(add) => {
                let command = if add { "stencil.add_quick" } else { "stencil.remove_quick" };
                self.execute(command, &json!({"stencil": stencil, "master": master.id}))
            }
            menus::MasterChoice::Help => self.execute("window.masterHelp", &copy_entry(master)),
        };
        if let Err(e) = done {
            self.set_notice(&e.to_string());
        }
    }

    /// Whether the master `master` is one of the Quick Shapes the window lists for the stencil `stencil`.
    fn is_quick_shape(&self, stencil: &str, master: &str) -> bool {
        self.ui
            .stencils
            .list
            .as_ref()
            .and_then(|list| list.iter().find(|s| s.id == stencil && !s.is_gathered()))
            .is_some_and(|s| s.masters.iter().take(s.quick).any(|m| m.id == master))
    }

    /// Whether a tile shows a tooltip: Options, Advanced, Show Shapes window ScreenTips.
    pub(crate) fn shapes_tips(&self) -> bool {
        self.prefs().map_or(!self.ui.stencils.pane.tips_off, |profile| profile.get().interface.shapes_window_tips)
    }

    /// Sets Show Shapes window ScreenTips: kept with the person's settings, shortly after and when the window closes.
    pub(crate) fn set_shapes_tips(&mut self, shown: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.shapes_window_tips = shown);
            }
            None => self.ui.stencils.pane.tips_off = !shown,
        }
    }

    /// Gives each master of a stencil file the list gave no prompt the one the file's master states (`Prompt`): its tile's accessible description, and
    /// never a line of its tip.
    fn fill_prompts(&self, list: &mut [StencilInfo]) {
        for master in list.iter_mut().flat_map(|s| s.masters.iter_mut()).filter(|m| m.prompt.is_none()) {
            let Some(opened) = master.stencil.as_deref().and_then(|id| self.session.stencils().get(id)) else { continue };
            let entry = master.id.parse::<u32>().ok().and_then(|id| opened.entry_by_id(id));
            let said = entry.and_then(|e| opened.prompt(e));
            master.prompt = said.and_then(stencils::prompt_of);
        }
    }

    /// The masters selected in the gallery, in the order chosen: those of the stencil on view that it still lists.
    pub(crate) fn selected_masters(&mut self) -> Vec<MasterInfo> {
        let stencils = self.stencil_list();
        let current = self.current_stencil_index();
        let Some(stencil) = stencils.get(current) else { return Vec::new() };
        let by_key: std::collections::HashMap<String, &MasterInfo> = stencil.masters.iter().map(|m| (m.key(), m)).collect();
        self.ui.stencils.pane.selection.keys().iter().filter_map(|key| by_key.get(key).map(|m| (*m).clone())).collect()
    }

    /// Whether `shapes.insertSelected` can run now: a shape can be dropped and a master is selected.
    pub(crate) fn insert_selected_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("shape.drop")?;
        if self.ui.shape_data.ask.is_some() {
            return Err("Finish the current Shape Data question before inserting more shapes.".to_owned());
        }
        let count = self.ui.stencils.pane.selection.keys().len();
        if count == 0 {
            return Err(NO_MASTER_SELECTED.to_owned());
        }
        let limit = diacraft_engine::MAX_BATCH_STEPS;
        if count > limit {
            return Err(format!("{count} masters are selected. Select at most {limit} masters to insert at once."));
        }
        Ok(())
    }

    /// The `shapes.insertSelected` command (Ctrl+Enter): the selected masters are put on the page, in one undo step.
    pub(crate) fn command_insert_selected(&mut self) -> diacraft_engine::Result<()> {
        let masters = self.selected_masters();
        if masters.is_empty() {
            return Err(diacraft_engine::EngineError::Disabled { cmd: "shapes.insertSelected".to_owned(), reason: NO_MASTER_SELECTED.to_owned() });
        }
        self.insert_masters(&masters);
        Ok(())
    }

    /// Whether `shapes.copy` of the selected masters can run now.
    pub(crate) fn copy_masters_enabled(&self) -> std::result::Result<(), String> {
        if self.session.document().is_none() {
            return Err("no document open".to_owned());
        }
        let count = self.ui.stencils.pane.selection.keys().len();
        if count == 0 {
            return Err(NO_MASTER_SELECTED.to_owned());
        }
        let limit = diacraft_engine::MAX_BATCH_STEPS;
        if count > limit {
            return Err(format!("{count} masters are selected. Select at most {limit} masters to copy at once."));
        }
        Ok(())
    }

    /// The `shapes.copy` command (a master menu's Copy, Ctrl+C in the gallery): `stencil.copy` of the master named, or else of the masters selected, for the page on
    /// view. A person's copy is the system clipboard's too, as a copy of shapes is.
    pub(crate) fn command_copy_masters(&mut self, master: Option<&str>, stencil: Option<&str>) -> diacraft_engine::Result<()> {
        let refused = |msg: &str| diacraft_engine::EngineError::BadParams { cmd: "shapes.copy".to_owned(), msg: msg.to_owned() };
        let masters: Vec<serde_json::Value> = match (master, stencil) {
            (Some(master), stencil) => vec![json!({"master": master, "stencil": stencil})],
            (None, Some(_)) => return Err(refused("`stencil` goes with `master`")),
            (None, None) => self.selected_masters().iter().map(copy_entry).collect(),
        };
        if masters.is_empty() {
            return Err(diacraft_engine::EngineError::Disabled { cmd: "shapes.copy".to_owned(), reason: NO_MASTER_SELECTED.to_owned() });
        }
        let params = match self.current_page() {
            Some(page) => json!({"masters": masters, "page": page}),
            None => json!({"masters": masters}),
        };
        self.execute("stencil.copy", &params)?;
        self.queue_system_copy(String::new());
        Ok(())
    }

    /// The `shapes.moveStencil` command: the stencil `id` takes the place `to` among the stencils of the title list, or moves
    /// `by` places (negative: up).
    pub(crate) fn command_move_stencil(&mut self, id: &str, to: Option<i64>, by: Option<i64>) -> diacraft_engine::Result<()> {
        let refused = |msg: String| diacraft_engine::EngineError::BadParams { cmd: "shapes.moveStencil".to_owned(), msg };
        let list = self.stencil_list();
        let order = stack::movable(&list);
        let Some(at) = order.iter().position(|o| o == id) else {
            return Err(refused(format!("no stencil `{}` can be moved in the title list", diacraft_engine::shown(id, 32))));
        };
        let target = match (to, by) {
            (Some(to), None) => to,
            (None, Some(by)) => i64::try_from(at).unwrap_or(i64::MAX).saturating_add(by),
            _ => return Err(refused("give `to` (a place from 0) or `by` (places to move), one of them".to_owned())),
        };
        let target = usize::try_from(target.max(0)).unwrap_or(usize::MAX);
        let Some(order) = stack::moved(&order, id, target) else { return Ok(()) };
        self.ui.stencils.order = order;
        if self.ui.stencils.fixed {
            if let Some(list) = &mut self.ui.stencils.list {
                stack::put_in_order(Arc::make_mut(list).as_mut_slice(), &self.ui.stencils.order);
            }
        } else {
            self.ui.stencils.forget_list();
        }
        let _ = self.stencil_list();
        Ok(())
    }

    /// What the window's state says of the pane: floating, the selected masters' ids, the part that has the keyboard, the stencils in the title
    /// list's order and whether the tiles have tips.
    pub(crate) fn shapes_pane_state(&self) -> [(&'static str, serde_json::Value); 5] {
        let pane = &self.ui.stencils.pane;
        let selected: Vec<&str> = pane.selection.keys().iter().map(|k| master_of_key(k)).collect();
        let order = self.ui.stencils.list.as_ref().map(|list| stack::movable(list)).unwrap_or_default();
        [
            ("shapesFloating", json!(self.ui.panes.floats.is_floating(Window::Shapes))),
            ("shapesSelection", json!(selected)),
            ("shapesFocus", json!(pane.focus)),
            ("stencilOrder", json!(order)),
            ("shapesTips", json!(self.shapes_tips())),
        ]
    }
}

impl DiacraftApp {
    /// The stencils the window lists: the session's `stencil.list` (its own and the files opened), read again when the stencils opened change, or when the page on view has other units (a master
    /// with a US and a metric size is listed at the size a drop on that page has).
    pub fn stencil_list(&mut self) -> Arc<Vec<StencilInfo>> {
        if !self.ui.stencils.fixed {
            let page = self.current_page();
            let units = self.session.document().zip(page).map_or(Units::Us, |(doc, page)| Units::of_page(doc, page));
            // The built-in stencils that are open change with the drawing's template, so they are part of what the list was read for.
            let stencils = self.session.stencils();
            let opened: Vec<String> = stencils
                .open_builtins()
                .iter()
                .map(|id| (*id).to_owned())
                .chain(stencils.iter().map(|s| s.id().to_owned()))
                .chain(stencils.awaited().iter().map(|a| format!("awaited {}", a.id())))
                .chain(std::iter::once(units.word().to_owned()))
                .collect();
            if self.ui.stencils.list.is_none() || self.ui.stencils.listed_for != opened {
                let of_page = page.map_or_else(|| json!({}), |page| json!({"page": page}));
                let answer = self.session.execute("stencil.list", &of_page).ok();
                let mut read = answer.as_ref().map(stencils::parse).unwrap_or_else(stencils::builtin);
                let mut available = answer.as_ref().map(stencils::parse_available).unwrap_or_default();
                // The Quick Shapes of the drawing: each stencil's group is put first in it, and the Quick Shapes stencil gathers them all (`stencil.quick`). A drawing that is not
                // open has each stencil's own.
                if let Ok(quick) = self.session.execute("stencil.quick", &of_page)
                    && let Some(gathered) = stencils::apply_quick(&mut read, &quick)
                {
                    read.push(gathered);
                }
                // A bundled stencil whose file has not come is listed by its title, where it will stand, and is not offered again by More Shapes.
                list_awaited(self.session.stencils().awaited(), &mut read, &mut available);
                self.ui.stencils.available = Arc::new(available);
                if let Some(found) = &self.ui.stencils.search {
                    let mut found = found.stencil.clone();
                    stencils::size_for(&mut found.masters, units);
                    read.push(found);
                }
                self.fill_prompts(&mut read);
                // The titles stand in the order the person gave them, and the Quick Shapes stencil gathers the groups in that order.
                stack::put_in_order(&mut read, &self.ui.stencils.order);
                self.ui.stencils.list = Some(Arc::new(read));
                self.ui.stencils.listed_for = opened;
            }
        }
        let list = Arc::clone(self.ui.stencils.list.get_or_insert_with(|| Arc::new(stencils::builtin())));
        let selected = self.ui.stencils.current.as_ref().and_then(|id| list.iter().find(|s| &s.id == id)).or(list.first()).map(|s| s.id.clone());
        // While a search is on, its results are the view: no other stencil is on view beside them. Whatever puts another
        // stencil on view (a command, More Shapes opening one, a template that opens others) ends the search, and the stencil it chose shows with the box empty.
        if self.ui.stencils.search.is_some() && selected.as_deref() != Some(stencils::SEARCH_ID) && list.iter().any(|s| s.kind == Kind::Search) {
            self.ui.stencils.search = None;
            self.ui.stencils.before_search = None;
            self.ui.stencils.forget_list();
            self.ui.stencils.reset_scroll = true;
            return self.stencil_list();
        }
        if selected != self.ui.stencils.filter_stencil {
            // The search results show the words that were searched for, in the box; on any other stencil the box starts empty.
            let shows_search = selected.as_deref() == Some(stencils::SEARCH_ID);
            self.ui.stencils.filter_stencil = selected;
            if !shows_search {
                self.ui.stencils.filter.clear();
            }
            self.ui.stencils.reset_scroll = true;
            // Another stencil is on view: nothing of it is selected yet, and its title row comes into view (the results have no title row).
            self.ui.stencils.pane.selection.clear();
            self.ui.stencils.pane.roving = None;
            self.ui.stencils.pane.reveal_title = self.ui.stencils.filter_stencil.clone().filter(|_| !shows_search);
            self.cancel_hidden_tile_drag();
        }
        list
    }

    /// The place in the list of the stencil whose masters are shown: the one chosen, else the first.
    pub(crate) fn current_stencil_index(&mut self) -> usize {
        let list = self.stencil_list();
        self.ui.stencils.current.as_ref().and_then(|id| list.iter().position(|s| &s.id == id)).unwrap_or(0)
    }

    /// The id of the stencil whose masters are shown.
    pub fn current_stencil(&mut self) -> Option<String> {
        let at = self.current_stencil_index();
        self.stencil_list().get(at).map(|s| s.id.clone())
    }

    /// Makes the stencil with this id or name (any case) the one whose masters are shown. → whether there is one.
    pub fn show_stencil(&mut self, which: &str) -> bool {
        // A title a family keeps for a built-in stencil shows it too.
        let titled = diacraft_engine::stencil::find_stencil(which).map(|s| s.id);
        let found = self
            .stencil_list()
            .iter()
            .find(|s| s.id.eq_ignore_ascii_case(which) || s.name.eq_ignore_ascii_case(which) || titled == Some(s.id.as_str()))
            .map(|s| s.id.clone());
        let known = found.is_some();
        if let Some(id) = found {
            self.ui.stencils.current = Some(id);
            self.stencil_list();
        }
        known
    }

    /// UI and API share one bounded normalization path; the document and its undo history are untouched.
    pub(crate) fn set_shape_filter(&mut self, query: &str) {
        self.stencil_list();
        let query = normalized_filter(query, FILTER_CHARS);
        if query != self.ui.stencils.filter {
            // Words taken out of the box until the prompt shows again reset the search.
            let emptied = query.trim().is_empty() && self.ui.stencils.search.is_some();
            self.ui.stencils.filter = query;
            self.ui.stencils.reset_scroll = true;
            self.cancel_hidden_tile_drag();
            if emptied {
                self.reset_search();
            }
        }
    }

    /// The `shapes.search` command: searches every stencil for the words of `text` (`stencil.search`) and shows the results as the stencil `search`, each stencil's matches under its
    /// name, in the order of the names, four to a heading until More results shows more. Blank text clears the search (and the stencil shown before it is shown again). `mode` (`all` or `any`) sets whether a master needs every word or one (Options, Advanced,
    /// Shape search: AND is the default) and, alone, searches the words of the last search again. A refusal is the engine's, in words, and the results stay as they were.
    pub(crate) fn command_search(&mut self, text: Option<&str>, mode: Option<&str>) -> diacraft_engine::Result<()> {
        if let Some(mode) = mode {
            self.ui.stencils.search_any = match mode.trim() {
                "all" => false,
                "any" => true,
                other => {
                    return Err(diacraft_engine::EngineError::BadParams {
                        cmd: "shapes.search".to_owned(),
                        msg: format!("`mode` must be `all` or `any`, not `{}`", diacraft_engine::shown(other, 16)),
                    });
                }
            };
        }
        let words = match text {
            Some(text) => normalized_filter(text, FILTER_CHARS),
            None => self.ui.stencils.search.as_ref().map(|f| f.text.clone()).unwrap_or_default(),
        };
        if words.trim().is_empty() {
            self.reset_search();
            return Ok(());
        }
        let any = self.ui.stencils.search_any;
        let answer = self.execute("stencil.search", &json!({"text": words, "mode": if any { "any" } else { "all" }}))?;
        let Some(found) = stencils::parse_search(&answer) else {
            return Err(diacraft_engine::EngineError::Internal { cmd: "shapes.search".to_owned(), msg: "the search answered no results".to_owned() });
        };
        if self.ui.stencils.search.is_none() {
            self.ui.stencils.before_search = self.current_stencil();
        }
        self.ui.stencils.search = Some(found);
        self.ui.stencils.filter = words;
        self.ui.stencils.current = Some(stencils::SEARCH_ID.to_owned());
        self.ui.stencils.forget_list();
        let _ = self.stencil_list();
        self.ui.stencils.reset_scroll = true;
        Ok(())
    }

    /// What `window_state` says of the search for shapes: `null` when none is shown, else the words, the mode, how many masters matched and how many are listed, and whether the
    /// search reached the end.
    pub(crate) fn shape_search_state(&self) -> serde_json::Value {
        let Some(found) = self.ui.stencils.search.as_ref() else { return serde_json::Value::Null };
        json!({
            "text": found.text,
            "mode": if self.ui.stencils.search_any { "any" } else { "all" },
            "matches": found.matches,
            "listed": found.stencil.masters.len(),
            "complete": found.complete,
        })
    }

    /// Clears the search (Stop search, blank words, a command): its results go, the title list comes back as it was, and the stencil that was shown before the search is shown again
    /// with the box empty. The results are always the view while they last, so this is where a search ends (the other way is another stencil put on view, `stencil_list`).
    fn reset_search(&mut self) {
        if self.ui.stencils.search.take().is_none() {
            return;
        }
        self.ui.stencils.current = self.ui.stencils.before_search.take();
        self.ui.stencils.filter.clear();
        self.ui.stencils.forget_list();
        let _ = self.stencil_list();
        self.ui.stencils.reset_scroll = true;
    }

    /// A master of the Shapes window let go **inside the gallery** ("a person adds or removes them by dragging across the divider"): let go above the divider
    /// it becomes a Quick Shape of its stencil, at the tile it was let go on (the end when on none), and let go below it, it is one no more. → whether the window took it (the pointer
    /// was in either part), so that it is not dropped on the page.
    pub(crate) fn drop_in_gallery(&mut self, ctx: &egui::Context, master: &MasterInfo) -> bool {
        let Some(pointer) = ctx.input(|i| i.pointer.latest_pos()) else { return false };
        // A window that floats is over the drawing: a master let go on it, outside the gallery, goes nowhere.
        let on_floating = self.ui.panes.floats.covers(pointer);
        let Some(zones) = self.ui.stencils.zones.clone() else { return on_floating };
        let result = if zones.quick.contains(pointer) {
            let at = zones.tiles.iter().position(|r| r.contains(pointer));
            let mut params = json!({"stencil": zones.stencil, "master": master.id});
            if let (Some(at), Some(map)) = (at, params.as_object_mut()) {
                map.insert("at".to_owned(), json!(at));
            }
            self.execute("stencil.add_quick", &params)
        } else if zones.rest.contains(pointer) {
            self.execute("stencil.remove_quick", &json!({"stencil": zones.stencil, "master": master.id}))
        } else {
            return on_floating;
        };
        if let Err(e) = result {
            self.set_notice(&e.to_string());
        }
        true
    }

    /// The pane's keys (`keys.rs`), and the search box's: egui releases a text field's focus on Escape before drawing, so that frame is reserved before
    /// canvas shortcuts run.
    pub(crate) fn prepare_shape_filter_keys(&mut self, ctx: &egui::Context) {
        self.prepare_pane_keys(ctx);
        self.ui.stencils.filter_keys_held = false;
        if let Some(id) = self.ui.stencils.filter_focus {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                ctx.memory_mut(|m| m.surrender_focus(id));
                self.ui.stencils.filter_focus = None;
                self.ui.stencils.filter_keys_held = true;
            } else {
                self.ui.stencils.filter_keys_held = ctx.memory(|m| m.has_focus(id));
            }
        }
    }

    /// Hands the keyboard to the drawing after a primary drag on it or a master dropped on it: the search box keeps its words and its results, but its field
    /// no longer takes the keys that act on the drawing (Ctrl+Z, Delete and the rest). A part of the pane that had the keyboard lets go of it; nothing else that
    /// has the focus is touched.
    pub(crate) fn give_keyboard_to_drawing(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.ui.stencils.filter_focus.take()
            && ctx.memory(|m| m.has_focus(id))
        {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        if let Some(id) = self.ui.stencils.pane.held_focus.take()
            && ctx.memory(|m| m.has_focus(id))
        {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        self.ui.stencils.filter_keys_held = false;
    }

    pub(crate) fn shape_filter_keys_held(&self) -> bool {
        self.ui.stencils.filter_keys_held
    }

    pub(crate) fn shape_filter_count(&self) -> usize {
        self.ui
            .stencils
            .list
            .as_ref()
            .and_then(|list| self.ui.stencils.current.as_ref().and_then(|id| list.iter().find(|s| &s.id == id)).or(list.first()))
            .map_or(0, |s| {
                // The search results are not narrowed by name.
                let query = if s.kind == Kind::Search { String::new() } else { self.ui.stencils.filter.to_lowercase() };
                s.masters.iter().filter(|m| m.name.to_lowercase().contains(&query)).count()
            })
    }

    /// What a master's tile shows: its figure in code (a built-in master), its icon (a master of a stencil file that has one), its own outline (read once),
    /// or a box.
    pub(crate) fn art_of(&mut self, ctx: &egui::Context, master: &MasterInfo) -> Art {
        if master.stencil.is_none()
            && let Some(base) = stencils::drawn_in_code(&master.name)
        {
            return Art::Icon(base);
        }
        if !self.read_for_tile(master) {
            return Art::Box(master.width, master.height);
        }
        let key = master.key();
        if master.icon && !self.ui.stencils.icons.contains_key(&key) {
            let texture = self.icon_texture(ctx, master, &key);
            let bytes = texture.as_ref().map_or(0, |t| t.size().into_iter().fold(4, usize::saturating_mul));
            self.ui.stencils.icons.insert(key.clone(), texture, bytes);
        }
        if let Some(Some(texture)) = self.ui.stencils.icons.get(&key) {
            return Art::Image(texture.id(), texture.size_vec2().into());
        }
        // A figure that cannot be read yet is drawn as a box for this frame, and asked for again in a later one.
        match self.outline_of(master) {
            Some(figure) => Art::Outline(figure),
            None => Art::Box(master.width, master.height),
        }
    }

    /// Whether the window's session holds the stencil that `master`'s picture is read from. A search result of a bundled stencil that is closed is of a file the session has not
    /// read: **it is read now, once, and the stencil is not opened** (in the browser the file is asked for first, and the tile is a box until it comes). A master of a built-in stencil, of a
    /// stencil file and of an open stencil is ready as it was. `false` where the file is not here, or cannot be read (not tried again), or is refused room while a file is being read (tried
    /// again when no read holds the budget).
    fn read_for_tile(&mut self, master: &MasterInfo) -> bool {
        let Some(id) = master.stencil.as_deref() else { return true };
        if self.session.stencils().get(id).is_some() || diacraft_engine::stencil::bundled_rows::find(id).is_none() {
            return true;
        }
        if self.ui.stencils.unreadable.contains(id) || self.stencil_file_state(id) != LoadState::Ready {
            return false;
        }
        if diacraft_engine::memory::reserved() == 0 {
            self.ui.stencils.deferred.remove(id);
        } else if self.ui.stencils.deferred.contains(id) {
            return false;
        }
        match self.session.load_bundled(id) {
            Ok(_) => true,
            Err(_) if diacraft_engine::memory::reserved() > 0 => {
                self.ui.stencils.deferred.insert(id.to_owned());
                false
            }
            Err(_) => {
                self.ui.stencils.unreadable.insert(id.to_owned());
                false
            }
        }
    }

    /// A master's own outline, for the preview of where it would be dropped: the figure the tile would show if it were drawn from the master's outline (read once, and kept with
    /// the tiles' figures). `None` where there is none, or it cannot be read yet.
    pub(crate) fn outline_of(&mut self, master: &MasterInfo) -> Option<Arc<stencils::Figure>> {
        let key = master.key();
        if !self.ui.stencils.figures.contains_key(&key) {
            let made = match self.figure_of_master(master) {
                Figured::Made(figure) => Some(Arc::new(figure)),
                Figured::CannotBe => None,
                Figured::Later => return None,
            };
            let bytes = made.as_ref().map_or(0, |figure| figure.held_bytes());
            self.ui.stencils.figures.insert(key.clone(), made, bytes);
        }
        self.ui.stencils.figures.get(&key).cloned().flatten()
    }

    /// The texture of a master's icon, if the engine has one and it is of a kind `icon_image` reads.
    fn icon_texture(&self, ctx: &egui::Context, master: &MasterInfo, key: &str) -> Option<egui::TextureHandle> {
        let stencil = self.session.stencils().get(master.stencil.as_deref()?)?;
        let entry = stencil.find(&master.id)?;
        let (format, bytes) = stencil.icon_bytes(entry).ok()?;
        let pixels = icon_image::decode(format.word(), &bytes)?;
        let image = egui::ColorImage::from_rgba_premultiplied([pixels.width, pixels.height], &pixels.premultiplied());
        Some(ctx.load_texture(format!("master-icon-{key}"), image, egui::TextureOptions::LINEAR))
    }

    /// The figure of a master from its own outline: a built-in master on a scratch drawing, a master of a stencil in a session of its own that has the stencil open as the window's session
    /// holds it ([`Figured::CannotBe`] when the window's session does not have it). **A stencil file is never read again for this**: the session takes the model the window
    /// read when the file was opened, so a read that holds the budget, a file that is gone and a link put in its place change nothing here. **A bundled stencil the window's session does not
    /// hold is read from the program's bytes, and when that is refused room because a file is being read** (the open thread holds the memory a read may use, and the stencil is past the room
    /// it is given beside it: `diacraft_engine::memory`) it is [`Figured::Later`]: it is not remembered as one that cannot be read, **and it is not asked for again while a read holds the budget**:
    /// the bytes are parsed on the window's thread each time it is asked for, until the room refuses it, and a frame asks for every tile of it. It is asked for once
    /// more when no read holds the budget.
    fn figure_of_master(&mut self, master: &MasterInfo) -> Figured {
        let Some(id) = &master.stencil else {
            // A master of a stencil whose file the browser has not fetched is a box for now, and asked for again once the file is here (a search result, the Quick Shapes).
            if let Some(file) = store::file_of(&master.id)
                && self.stencil_file_state(file) != LoadState::Ready
            {
                return Figured::Later;
            }
            return stencils::figure_of(master).map_or(Figured::CannotBe, Figured::Made);
        };
        if !self.read_for_tile(master) {
            return Figured::Later;
        }
        let reading = diacraft_engine::memory::reserved() > 0;
        if !reading {
            self.ui.stencils.deferred.clear();
        }
        if !self.ui.stencils.scratch.contains_key(id) {
            if self.ui.stencils.deferred.contains(id) {
                return Figured::Later;
            }
            self.ui.stencils.scratch_opens = self.ui.stencils.scratch_opens.saturating_add(1);
            // The model the window's session holds is taken, a stencil file's and a bundled stencil's; a bundled stencil it holds none of is opened by its id.
            let bundled = diacraft_engine::stencil::bundled_rows::find(id).is_some();
            let opened = if bundled { Scratch::open_bundled(id, &self.session) } else { Scratch::open_file(id, &self.session) };
            if bundled && opened.is_none() && diacraft_engine::memory::reserved() > 0 {
                self.ui.stencils.deferred.insert(id.clone());
                return Figured::Later;
            }
            self.ui.stencils.scratch.insert(id.clone(), opened);
        }
        match self.ui.stencils.scratch.get_mut(id).and_then(Option::as_mut).and_then(|scratch| scratch.figure(master)) {
            Some(figure) => Figured::Made(figure),
            None => Figured::CannotBe,
        }
    }
}

impl egui::TextBuffer for ShapeFilterBuffer<'_> {
    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<ShapeFilterBuffer<'static>>()
    }

    fn is_mutable(&self) -> bool {
        true
    }

    fn as_str(&self) -> &str {
        self.0
    }

    fn insert_text(&mut self, text: &str, char_index: egui::text::CharIndex) -> usize {
        let text = normalized_filter(text, FILTER_CHARS.saturating_sub(self.0.chars().count()));
        egui::TextBuffer::insert_text(self.0, &text, char_index)
    }

    fn delete_char_range(&mut self, char_range: std::ops::Range<egui::text::CharIndex>) {
        egui::TextBuffer::delete_char_range(self.0, char_range);
    }
}

/// The side of a tile and the number of columns in a gallery `usable_width` wide (finite and over 0) that holds `total` tiles: the side is [`TILE_SIDE`] unless the
/// gallery is narrower, and as many columns as fit (at least one, at most one for each tile) are made. The width changes the count, never the side.
fn tile_grid(usable_width: f32, total: usize) -> (f32, usize) {
    let side = TILE_SIDE.min(usable_width);
    let columns = ((usable_width + TILE_GAP) / (side + TILE_GAP)).floor().clamp(1.0, total.max(1) as f32) as usize;
    (side, columns)
}

/// A master as `stencil.copy` names it: its id, and the stencil a drop of it names (`edit/drawing/tiles.rs`).
fn copy_entry(master: &MasterInfo) -> serde_json::Value {
    json!({"master": master.id, "stencil": master.stencil.as_ref().or(master.member_of.as_ref())})
}

/// The id of the master a tile's key names (`MasterInfo::key`).
fn master_of_key(key: &str) -> &str {
    key.rsplit('\u{1}').next().unwrap_or(key)
}

/// A chevron pointing left (to minimise) or right (to expand), centred on `c`.
fn paint_chevron(ui: &Ui, c: egui::Pos2, left: bool, colour: egui::Color32) {
    let s = 4.0;
    let dir = if left { -1.0 } else { 1.0 };
    let (a, b, z) = (pos2(c.x - dir * s * 0.5, c.y - s), pos2(c.x + dir * s * 0.5, c.y), pos2(c.x - dir * s * 0.5, c.y + s));
    ui.painter().line_segment([a, b], Stroke::new(1.5, colour));
    ui.painter().line_segment([b, z], Stroke::new(1.5, colour));
}

/// How many masters of `masters` have each name: a name two of them share is no alias of a tile.
fn name_counts(masters: &[MasterInfo]) -> std::collections::HashMap<&str, usize> {
    let mut names = std::collections::HashMap::new();
    for master in masters {
        *names.entry(master.name.as_str()).or_insert(0_usize) += 1;
    }
    names
}

/// How many of the `held` results of a heading show after `presses` presses of More results: four, then all of them.
fn shown_of(held: usize, presses: u8) -> usize {
    match presses {
        0 => held.min(SHOWN_AT_FIRST),
        _ => held,
    }
}

/// Cuts each run of the search results to the results its heading shows after the presses of More results in `presses` (by stencil id), and notes on a run that holds more that
/// More results stands under it.
pub(crate) fn fold_results(parts: &mut [Section<'_>], presses: &stencils::Presses) {
    for part in parts {
        let Some(home) = part.masters.first().copied().and_then(|m| m.home.as_ref()) else { continue };
        let shown = shown_of(part.masters.len(), presses.get(&home.id).copied().unwrap_or(0));
        if shown < part.masters.len() {
            part.masters.truncate(shown);
            part.more = Some(home.id.as_str());
        }
    }
}

/// The runs the gallery of `stencil` is laid out in, with only the masters whose names hold `query` (lower case). **A stencil**: its Quick Shapes, a divider, the rest. A stencil file, and a
/// stencil whose group the drawing emptied, shows the hint above the divider when the group is empty. **The Quick Shapes stencil**: a run for each stencil, headed by its name when there are
/// several; none when no stencil has a group, and the gallery says so. **The search results**: a run for each stencil that has a match, headed by its name.
pub(crate) fn sections<'a>(stencil: &'a StencilInfo, query: &str) -> Vec<Section<'a>> {
    let wanted = |m: &&MasterInfo| query.is_empty() || m.name.to_lowercase().contains(query);
    match stencil.kind {
        Kind::Normal => {
            let (group, rest) = stencil.masters.split_at(stencil.quick.min(stencil.masters.len()));
            let group: Vec<&MasterInfo> = group.iter().filter(wanted).collect();
            let rest: Vec<&MasterInfo> = rest.iter().filter(wanted).collect();
            let empty = stencil.quick == 0 && (stencil.customized || !stencil.builtin);
            let hint = (empty && query.is_empty()).then_some(QUICK_HINT);
            let mut out = Vec::new();
            let has_group = !group.is_empty() || hint.is_some();
            if has_group {
                out.push(Section { heading: None, hint, masters: group, divider: false, quick: true, more: None });
            }
            if !rest.is_empty() {
                out.push(Section { heading: None, hint: None, masters: rest, divider: has_group, quick: false, more: None });
            }
            out
        }
        Kind::Quick | Kind::Search => {
            let mut out: Vec<Section<'a>> = Vec::new();
            let mut last: Option<&str> = None;
            for m in stencil.masters.iter().filter(wanted) {
                let home = m.home.as_ref().map(|h| (h.id.as_str(), h.name.as_str()));
                if out.is_empty() || last != home.map(|h| h.0) {
                    out.push(Section { heading: home.map(|h| h.1), hint: None, masters: Vec::new(), divider: false, quick: false, more: None });
                    last = home.map(|h| h.0);
                }
                if let Some(section) = out.last_mut() {
                    section.masters.push(m);
                }
            }
            // The Quick Shapes stencil names a stencil's group when there are several: several stencils, whatever the filter leaves.
            let homes = stencil
                .masters
                .iter()
                .filter_map(|m| m.home.as_ref().map(|h| h.id.as_str()))
                .fold((None, 0_usize), |(last, n), id| (Some(id), n + usize::from(last != Some(id))));
            if stencil.kind == Kind::Quick && homes.1 < 2 {
                for section in &mut out {
                    section.heading = None;
                }
            }
            out
        }
    }
}

/// A cross of two strokes about `c`, `half` points to each side: the box's cross, and Stop search.
fn paint_cross(ui: &Ui, c: egui::Pos2, half: f32, colour: egui::Color32) {
    for (from, to) in [(vec2(-half, -half), vec2(half, half)), (vec2(-half, half), vec2(half, -half))] {
        ui.painter().line_segment([c + from, c + to], Stroke::new(1.2, colour));
    }
}

/// A tile's figure as a thin, unfilled graphite outline; bitmap icons keep their own appearance.
pub(crate) fn paint_art(painter: &egui::Painter, rect: Rect, art: &Art, t: &Tokens, enabled: bool) {
    let ink = if enabled { t.stencil_ink } else { t.stencil_ink_disabled };
    let side = rect.width().min(rect.height());
    let pen = Stroke::new(icons::STENCIL_STROKE_WIDTH, ink);
    match art {
        Art::Icon(base) => icons::paint_stencil(painter, rect, *base, t, enabled),
        Art::Image(texture, (w, h)) => {
            // The icon keeps its proportions inside the square, and its own colours (a quiet one is dimmed).
            let fit = side / w.max(*h).max(1.0);
            let shown = Rect::from_center_size(rect.center(), vec2(w * fit, h * fit));
            let tint = if enabled { t.image_tint } else { t.image_tint_disabled };
            painter.image(*texture, shown, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
        }
        Art::Box(w, h) => {
            let longest = w.max(*h).max(1.0e-6);
            let size = vec2((w / longest) as f32, (h / longest) as f32) * side * 0.76;
            painter.rect(Rect::from_center_size(rect.center(), size), CornerRadius::same(2), t.stencil_fill, pen, StrokeKind::Inside);
        }
        Art::Outline(figure) => {
            // The figure fits a square with a margin; its longer side is that square's side, and y runs up.
            let square = Rect::from_center_size(rect.center(), vec2(side, side)).shrink(side * 0.12);
            let scale = f64::from(square.width());
            let (aw, ah) = figure.aspect;
            let origin = pos2(square.center().x - (aw * scale / 2.0) as f32, square.center().y + (ah * scale / 2.0) as f32);
            let at = |p: &P| pos2(origin.x + (p.0 * scale) as f32, origin.y - (p.1 * scale) as f32);
            for (points, _) in &figure.areas {
                if figure.separate_strokes {
                    // This contour already repeats its first point. Separate edges prevent
                    // acute shoulder joins from meeting across gaps in compact previews.
                    for pair in points.windows(2) {
                        if let [a, b] = pair {
                            painter.line_segment([at(a), at(b)], pen);
                        }
                    }
                } else {
                    painter.add(egui::Shape::closed_line(points.iter().map(at).collect(), pen));
                }
            }
            // The lines as the master's pattern says, and the marks of its line ends (`tile_ends.rs`).
            crate::stencils::tile_ends::paint(painter, figure, &at, pen, t.stencil_fill);
        }
    }
}

/// Puts the bundled stencils that wait for their files among `list`, each after the last stencil of its list that is there (first when none is), with no master: the gallery says
/// "Loading…" or why. They are taken out of `available`, which More Shapes offers to open.
fn list_awaited(awaited: &[diacraft_engine::stencil::Awaited], list: &mut Vec<StencilInfo>, available: &mut Vec<stencils::AvailableStencil>) {
    for one in awaited {
        if list.iter().any(|s| s.id == one.id()) {
            continue;
        }
        let Some(listing) = one.listing() else { continue };
        let Some(info) = stencils::parse(&json!({ "stencils": [listing] })).into_iter().next() else { continue };
        let after = list.iter().rposition(|s| s.kind == Kind::Normal && one.before().contains(&s.id.as_str()));
        let at = after.map_or(0, |found| found.saturating_add(1)).min(list.len());
        list.insert(at, info);
        available.retain(|offered| offered.id != one.id());
    }
}

/// Inspect at most 4,096 input characters: each CR/LF becomes a space, other controls are removed,
/// then retained Unicode characters are capped. Control-only input cannot make this scan unbounded.
/// This is idempotent after egui's own CR/LF-to-space paste preprocessing.
fn normalized_filter(text: &str, remaining: usize) -> String {
    text.chars().take(FILTER_SCAN_CHARS).map(|c| if matches!(c, '\r' | '\n') { ' ' } else { c }).filter(|c| !c.is_control()).take(remaining).collect()
}

/// Fit names to one row while full names remain in tooltips and accessibility labels. → whether the name was cut.
fn single_line(ui: &Ui, rect: Rect, text: &str, font: egui::FontId, colour: egui::Color32) -> bool {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, colour, rect.width().max(1.0));
    job.wrap.max_rows = 1;
    job.wrap.overflow_character = Some('…');
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let cut = galley.elided;
    ui.painter().with_clip_rect(rect.intersect(ui.clip_rect())).galley(pos2(rect.left(), rect.center().y - galley.size().y * 0.5), galley, colour);
    cut
}

fn gallery_message(ui: &mut Ui, width: f32, message: &str, t: &Tokens) {
    let galley = ui.painter().layout(message.to_owned(), theme::font(12.0), t.text_dim, (width - PAD * 2.0).max(1.0));
    let (r, response) = ui.allocate_exact_size(vec2(width, galley.size().y), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, message));
    ui.painter().galley(r.min + vec2(PAD, 0.0), galley, t.text_dim);
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/shapes_window/tests.rs"]
mod tests;
