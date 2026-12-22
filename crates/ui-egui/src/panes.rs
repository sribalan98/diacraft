//! The docking panes at the right of the drawing area.
//!
//! The window keeps which panes are open, in which spaces and which tab of a space is on top (`PanesState`), per window and not in the
//! drawing. The panes read what the window already knows (the scene, the formatting of the selection, the view), and every change they make is a
//! command; only a pane's own view (Format Shape's tab, the open sections of its Effects tab, `effect_sections.rs`) is not. A pane opens from View,
//! Task Panes (`window.pane`), the launcher of Shape Styles, F3 for Format Shape and the page's context menu. Its header menu docks it with
//! another pane or alone, or floats it over the drawing (`inner_window.rs`, `PanesState::floats`). Ours, where no specification settles it: the
//! spaces share the dock's height equally, a pane opens in a space of its own at the bottom of the stack, and the dock is from 200 points to 45%
//! of the window wide.

mod accessibility;
pub(crate) mod alt_text;
mod data_graphic_fields;
mod effect_3d;
mod effect_art;
mod effect_fields;
mod effect_sections;
mod explorer;
pub(crate) mod external_data;
mod fields;
mod format_fx;
mod format_shape;
mod issues;
pub(crate) mod measure;
mod pan_zoom;
mod pane;
mod rounding_presets;
mod section_folds;
mod shape_data;
mod shape_data_sets;
mod size_position;
mod space;
mod step_buttons;

pub use explorer::Branch;
pub use pane::Pane;
pub use space::Space;

use egui::{Align2, CornerRadius, Frame, Rect, Sense, Stroke, Ui, UiBuilder, pos2, vec2};
use serde_json::Value;

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::panes::external_data::DataDock;
use crate::window::inner_window::{Floats, Window};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour, paint_button_bg, text_width};
pub(crate) use fields::FieldState;
pub(crate) use pan_zoom::PanZoomState;

/// The height of a space's header, in points.
const HEAD_H: f32 = 28.0;
/// The height of the tab row of a space that holds more than one pane.
const TABS_H: f32 = 26.0;
/// The room between two spaces.
const GAP: f32 = 4.0;
/// The narrowest and the default widest the dock is, in points.
const MIN_W: f32 = 200.0;
const MAX_W: f32 = 460.0;
/// How wide the dock is the first time it opens, kept as the person leaves it (a width that followed the window's width at the first frame would be
/// that of the small window the app starts in).
const DEFAULT_W: f32 = 280.0;

/// What the window remembers of its panes: the spaces from the top of the stack down, and what the panes keep between frames.
#[derive(Default)]
pub(crate) struct PanesState {
    pub spaces: Vec<Space>,
    /// The windows that float over the drawing, the Shapes window and the panes, and where each last stood (`inner_window.rs`). A pane that floats is open and in no space.
    pub(crate) floats: Floats,
    /// The menu buttons of the panes' headers the last frame drew, docked or floating, in the order F6 goes through them (`shapes_window/keys.rs`).
    pub(crate) buttons: Vec<(Pane, egui::Id)>,
    /// A menu a key opened is to give the keyboard to its first row.
    pub(crate) focus_menu: bool,
    /// The panes the dock drew in this frame: one that floats from its dock in the same frame is drawn floating in the next, so that none of its widgets is in two layers at once.
    pub(crate) drawn_docked: Vec<Pane>,
    /// The number field being typed in, and the words about the one that was refused (`fields.rs`).
    pub(crate) fields: FieldState,
    /// The last answer of `shape.placement`, which Size & Position shows (`size_position.rs`).
    pub(crate) size: size_position::PlacementCache,
    /// The tab of Format Shape and the colours its Solid choices start from (`format_shape.rs`).
    pub(crate) format: format_shape::FormatState,
    /// What Pan & Zoom is doing with the pointer (`pan_zoom.rs`).
    pub(crate) pan_zoom: PanZoomState,
    /// The page of Drawing Explorer's tree last gone to, and the branches folded (`explorer.rs`).
    pub(crate) explorer: explorer::ExplorerState,
    /// The last `shapedata.list` the Shape Data window asked, and the variable list row being typed in (`shape_data.rs`).
    pub(crate) data: shape_data::DataCache,
    /// What the Shape Data Sets window has chosen and ticked, and the name being typed in it (`shape_data_sets.rs`).
    pub(crate) sets: shape_data_sets::SetsState,
    /// The last reading of the shapes' alt text that the Alt Text tab of Format Shape drew (`alt_text.rs`).
    pub(crate) alt: alt_text::AltCache,
    /// The Accessibility pane's last check, the finding selected and how often it has checked (`accessibility.rs`).
    pub(crate) access: accessibility::AccessState,
    /// The Issues pane's list, the issue selected and the box that says no issue was found (`issues.rs`).
    pub(crate) issues: issues::IssuesState,
    /// The field highlighted in Data Graphic Fields and the last reading of the page's fields (`data_graphic_fields.rs`).
    pub(crate) data_fields: data_graphic_fields::FieldsState,
}

/// What a press in a pane's menu chose.
enum Choice {
    Share(Pane),
    Own,
    /// Float Window (true) or Dock Window (false).
    Float(bool),
    Up,
    Down,
}

impl PanesState {
    /// Whether `pane` is open: in a space of the dock, or floating over the drawing.
    pub fn is_open(&self, pane: Pane) -> bool {
        self.is_docked(pane) || self.floats.is_floating(Window::Pane(pane))
    }

    /// Whether `pane` is in a space of the dock.
    pub(crate) fn is_docked(&self, pane: Pane) -> bool {
        self.spaces.iter().any(|s| s.panes.contains(&pane))
    }

    /// The panes in the spaces from the top down, one list a space: what the window state says. The panes that float are in `PanesState::floats`.
    pub fn layout(&self) -> Vec<Vec<&'static str>> {
        self.spaces.iter().map(|s| s.panes.iter().map(|p| p.word()).collect()).collect()
    }

    /// Opens `pane` in a space of its own at the bottom of the stack, or floating where it stood when it was closed while it floated. A pane that is open stays where it is.
    pub fn open(&mut self, pane: Pane) {
        if self.is_open(pane) {
            return;
        }
        match self.floats.take_reopen(Window::Pane(pane)) {
            Some(place) => self.floats.set(Window::Pane(pane), place),
            None => self.spaces.push(Space { panes: vec![pane], active: 0 }),
        }
    }

    /// Opens `pane` docked, in a space of its own at the bottom of the stack: a pane that floats is docked, and one that is docked stays where it is.
    pub(crate) fn open_docked(&mut self, pane: Pane) {
        self.floats.dock(Window::Pane(pane));
        if !self.is_docked(pane) {
            self.spaces.push(Space { panes: vec![pane], active: 0 });
        }
    }

    /// Takes `pane` out of its space; a space with nothing left goes. A pane that floats is not touched.
    pub(crate) fn leave_dock(&mut self, pane: Pane) {
        for space in &mut self.spaces {
            if let Some(at) = space.panes.iter().position(|p| *p == pane) {
                space.panes.remove(at);
                space.active = space.active.min(space.panes.len().saturating_sub(1));
            }
        }
        self.spaces.retain(|s| !s.panes.is_empty());
    }

    /// Closes `pane`: it leaves its space, and a space with nothing left goes. A pane closed while it floats floats again where it stood when it opens.
    pub fn close(&mut self, pane: Pane) {
        self.leave_dock(pane);
        self.floats.close(Window::Pane(pane));
    }

    /// Puts `pane` in the space `with` is in, as a tab and the one on top; or, with no `with`, in a space of its own at the bottom. `pane` is opened if it is not
    /// open, and a pane that floats is docked. → false when `with` is not docked (nothing changes).
    pub fn dock(&mut self, pane: Pane, with: Option<Pane>) -> bool {
        if let Some(with) = with
            && (with == pane || !self.is_docked(with))
        {
            return with == pane && self.is_open(pane);
        }
        self.leave_dock(pane);
        self.floats.dock(Window::Pane(pane));
        match with.and_then(|w| self.spaces.iter().position(|s| s.panes.contains(&w))) {
            Some(at) => {
                if let Some(space) = self.spaces.get_mut(at) {
                    space.panes.push(pane);
                    space.active = space.panes.len() - 1;
                }
            }
            None => self.spaces.push(Space { panes: vec![pane], active: 0 }),
        }
        true
    }

    /// Puts `pane` on top of its space. → false when it is not open.
    pub fn raise(&mut self, pane: Pane) -> bool {
        for space in &mut self.spaces {
            if let Some(at) = space.panes.iter().position(|p| *p == pane) {
                space.active = at;
                return true;
            }
        }
        false
    }

    /// Moves the space `pane` is in one place up or down the stack.
    pub(crate) fn move_space(&mut self, pane: Pane, up: bool) {
        let Some(at) = self.spaces.iter().position(|s| s.panes.contains(&pane)) else { return };
        let to = if up { at.checked_sub(1) } else { Some(at + 1).filter(|n| *n < self.spaces.len()) };
        if let Some(to) = to {
            self.spaces.swap(at, to);
        }
    }
}

impl DiacraftApp {
    /// Whether `pane` is open.
    pub fn pane_open(&self, pane: Pane) -> bool {
        self.ui.panes.is_open(pane)
    }

    /// Whether a control that runs `window.pane` with `args` (the text of a JSON object) can run now, and if not why: the Shape
    /// Styles launcher opens Format Shape for the shapes selected and waits for one.
    pub(crate) fn pane_verdict(&self, args: &str) -> std::result::Result<(), String> {
        self.session.document().ok_or_else(|| "no document open".to_owned())?;
        let format_shape = serde_json::from_str::<Value>(args).ok().is_some_and(|v| v.get("pane").and_then(Value::as_str) == Some("format_shape"));
        if format_shape && self.ui.edit.selection().is_empty() { Err("nothing is selected".to_owned()) } else { Ok(()) }
    }

    /// `window.pane`: opens, closes or toggles a pane.
    pub(crate) fn pane_command(&mut self, name: &str, shown: Option<bool>) -> diacraft_engine::Result<()> {
        let pane = Pane::from_name(name).ok_or_else(|| {
            let names: Vec<&str> = Pane::ALL.iter().map(|p| p.word()).collect();
            diacraft_engine::EngineError::BadParams {
                cmd: "window.pane".to_owned(),
                msg: format!("no pane `{}`; the panes are: {}", diacraft_engine::shown(name, 32), names.join(", ")),
            }
        })?;
        // The External Data window is shown where it docks, which may be below the drawing.
        if pane == Pane::ExternalData {
            let on = shown.unwrap_or(!self.external_data_shown());
            self.set_external_data_shown(on);
            return Ok(());
        }
        match shown.unwrap_or(!self.ui.panes.is_open(pane)) {
            true => self.ui.panes.open(pane),
            false => self.ui.panes.close(pane),
        }
        Ok(())
    }

    /// `window.paneDock`: puts a pane in the space of another (tabs along the bottom), or in a space of its own.
    pub(crate) fn pane_dock_command(&mut self, name: &str, with: Option<&str>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.paneDock";
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: ID.to_owned(), msg };
        let pane = Pane::from_name(name).ok_or_else(|| bad(format!("no pane `{}`", diacraft_engine::shown(name, 32))))?;
        let with = match with {
            None => None,
            Some(w) => Some(Pane::from_name(w).ok_or_else(|| bad(format!("no pane `{}`", diacraft_engine::shown(w, 32))))?),
        };
        // Docking the External Data window with a pane, or in a space of its own, moves it to the right dock. Nothing moves when the pane named is not docked.
        if pane == Pane::ExternalData && with.is_none_or(|w| w == pane || self.ui.panes.is_docked(w)) {
            self.set_external_data_dock(DataDock::Right);
        }
        if !self.ui.panes.dock(pane, with) {
            return Err(bad(format!("`{}` is not docked, so a pane cannot share its space", with.map_or("", Pane::title))));
        }
        Ok(())
    }

    /// `window.paneTab`: brings a pane that shares a space to the top of it.
    pub(crate) fn pane_tab_command(&mut self, name: &str) -> diacraft_engine::Result<()> {
        const ID: &str = "window.paneTab";
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: ID.to_owned(), msg };
        let pane = Pane::from_name(name).ok_or_else(|| bad(format!("no pane `{}`", diacraft_engine::shown(name, 32))))?;
        if !self.ui.panes.raise(pane) {
            return Err(bad(format!("`{}` is not open", pane.title())));
        }
        Ok(())
    }

    /// `window.paneMove`: moves the space of a pane one place up or down the stack.
    pub(crate) fn pane_move_command(&mut self, name: &str, up: bool) -> diacraft_engine::Result<()> {
        const ID: &str = "window.paneMove";
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: ID.to_owned(), msg };
        let pane = Pane::from_name(name).ok_or_else(|| bad(format!("no pane `{}`", diacraft_engine::shown(name, 32))))?;
        if !self.ui.panes.is_open(pane) {
            return Err(bad(format!("`{}` is not open", pane.title())));
        }
        self.ui.panes.move_space(pane, up);
        Ok(())
    }

    /// The dock at the right of the drawing area, when a pane is open. Drawn before the page tabs and the drawing area, so that the tabs and the page keep the room
    /// that is left.
    pub(crate) fn right_dock(&mut self, ui: &mut Ui, t: Tokens) {
        // Where the Help pane is, when this frame draws it.
        self.help_area(None);
        self.ui.panes.buttons.clear();
        self.ui.panes.drawn_docked.clear();
        self.ui.panes.fields.next_frame();
        self.ui.panes.alt.next_frame();
        self.ui.panes.access.next_frame();
        self.ui.panes.issues.next_frame();
        // (A value typed in a field is sent at the top of the frame, by `ui`, whether or not a pane is open.)
        self.forget_stale_refusal();
        if self.ui.panes.spaces.is_empty() {
            return;
        }
        let screen = ui.ctx().content_rect().width();
        let max = (screen * 0.45).clamp(MIN_W, MAX_W);
        let default = DEFAULT_W.clamp(MIN_W, max);
        let panel = egui::Panel::right("panes")
            .resizable(true)
            .default_size(default)
            .size_range(MIN_W.min(max)..=max)
            .show_separator_line(false)
            .frame(Frame::new().fill(t.panel_fill))
            .show(ui, |ui| self.dock_spaces(ui, &t));
        let rect = panel.response.rect;
        ui.painter().vline(rect.left(), rect.y_range(), Stroke::new(1.0, t.separator));
        self.note("panes", rect, true);
    }

    fn dock_spaces(&mut self, ui: &mut Ui, t: &Tokens) {
        let area = ui.max_rect();
        // The spaces are laid in children of this ui, which add nothing to its used size: without this the panel would shrink to its narrowest.
        ui.set_min_size(area.size());
        let n = self.ui.panes.spaces.len().max(1);
        let each = ((area.height() - GAP * (n - 1) as f32) / n as f32).max(HEAD_H + 20.0);
        for index in 0..self.ui.panes.spaces.len() {
            let top = area.top() + index as f32 * (each + GAP);
            let rect = Rect::from_min_size(pos2(area.left(), top), vec2(area.width(), each));
            let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
            child.set_clip_rect(rect.intersect(area));
            self.draw_space(&mut child, t, index, rect);
            // The line between two spaces.
            if index + 1 < n {
                ui.painter().hline(area.x_range(), rect.bottom() + GAP / 2.0, Stroke::new(1.0, t.separator));
            }
        }
    }

    /// One space: the header of the pane on top, its body, and the tab row when the space holds more than one pane.
    fn draw_space(&mut self, ui: &mut Ui, t: &Tokens, index: usize, rect: Rect) {
        let Some(space) = self.ui.panes.spaces.get(index).cloned() else { return };
        let Some(pane) = space.on_top() else { return };
        let tabs = if space.panes.len() > 1 { TABS_H } else { 0.0 };
        self.ui.panes.floats.note_docked(Window::Pane(pane), rect.size());
        self.ui.panes.drawn_docked.push(pane);
        self.draw_pane(ui, t, pane, rect, tabs);
        if tabs > 0.0 {
            let row = Rect::from_min_max(pos2(rect.left(), rect.bottom() - tabs), rect.max);
            self.pane_tabs(ui, t, index, &space, row);
        }
    }

    /// A pane in `rect`, in its space of the dock or in a window of its own: its header and its body, and `tabs` points under them for the tab row of a space that holds
    /// several panes.
    pub(crate) fn draw_pane(&mut self, ui: &mut Ui, t: &Tokens, pane: Pane, rect: Rect, tabs: f32) {
        let head = Rect::from_min_size(rect.min, vec2(rect.width(), HEAD_H));
        let body = Rect::from_min_max(pos2(rect.left(), head.bottom()), pos2(rect.right(), (rect.bottom() - tabs).max(head.bottom())));
        // The Help pane has a bar that stays and a topic that scrolls under it, so it lays itself out (`help/pane.rs`), in a ui whose ids do not change when it is
        // drawn above a dialog instead (`help/over_dialog.rs`), so that its scroll and focus stay.
        if pane == Pane::Help {
            let whole = Rect::from_min_max(rect.min, pos2(rect.right(), body.bottom()));
            if self.help_dialog_up() {
                self.help_leave_to_dialog(whole);
            } else {
                self.help_area(Some(rect));
                let mut inner = ui.new_child(UiBuilder::new().max_rect(whole).scope_id(egui::Id::unique("help.pane")));
                inner.set_clip_rect(whole);
                self.help_space(&mut inner, t, whole);
            }
            return;
        }
        self.note(format!("pane.{}", pane.word()), rect, true);
        self.pane_head(ui, t, pane, head, rect);
        let mut inner = ui.new_child(UiBuilder::new().max_rect(body.shrink2(vec2(0.0, 0.0))));
        inner.set_clip_rect(body);
        // The External Data window has a list that scrolls and tabs of its own, so it lays itself out (`external_data/`).
        if pane == Pane::ExternalData {
            self.external_data_content(&mut inner, t, body);
            self.note("externaldata", body, true);
        } else {
            egui::ScrollArea::vertical().id_salt(("pane_body", pane.word())).auto_shrink([false, false]).show(&mut inner, |ui| {
                egui::Frame::new().inner_margin(egui::Margin { left: 10, right: 6, top: 8, bottom: 8 }).show(ui, |ui| {
                    ui.set_width(body.width() - 28.0);
                    match pane {
                        Pane::SizePosition => self.size_position_body(ui, t),
                        Pane::FormatShape => self.format_shape_body(ui, t),
                        Pane::PanZoom => self.pan_zoom_body(ui, t, body),
                        Pane::DrawingExplorer => self.explorer_body(ui, t),
                        Pane::ShapeData => self.shape_data_body(ui, t),
                        Pane::ShapeDataSets => self.shape_data_sets_body(ui, t),
                        Pane::Comments => self.comments_body(ui, t),
                        Pane::Accessibility => self.accessibility_body(ui, t),
                        Pane::Compare => self.compare_body(ui, t),
                        Pane::Issues => self.issues_body(ui, t),
                        Pane::DataGraphicFields => self.data_graphic_fields_body(ui, t),
                        Pane::RefreshConflicts => self.refresh_conflicts_body(ui, t),
                        // Drawn above.
                        Pane::Help | Pane::ExternalData => {}
                    }
                });
            });
        }
    }

    /// The Help pane in `area`: its header and its body. Noted as `pane.help`.
    pub(crate) fn help_space(&mut self, ui: &mut Ui, t: &Tokens, area: Rect) {
        let head = Rect::from_min_size(area.min, vec2(area.width(), HEAD_H));
        let body = Rect::from_min_max(pos2(area.left(), head.bottom()), pos2(area.right(), area.bottom().max(head.bottom())));
        self.note(format!("pane.{}", Pane::Help.word()), area, true);
        self.pane_head(ui, t, Pane::Help, head, area);
        let mut inner = ui.new_child(UiBuilder::new().max_rect(body));
        inner.set_clip_rect(body);
        self.help_pane_body(&mut inner, t, body);
    }

    /// The title, the menu of the docking choices and the close button. `whole` is the pane's rectangle, which its title drags out of the dock or about the drawing.
    fn pane_head(&mut self, ui: &mut Ui, t: &Tokens, pane: Pane, head: Rect, whole: Rect) {
        ui.painter().rect_filled(head, 0.0, t.panel_header_fill);
        ui.painter().hline(head.x_range(), head.bottom(), Stroke::new(1.0, t.separator));
        let close = Rect::from_center_size(pos2(head.right() - 16.0, head.center().y), vec2(22.0, 22.0));
        let menu = Rect::from_center_size(pos2(close.left() - 14.0, head.center().y), vec2(22.0, 22.0));
        // The title, cut where the buttons begin.
        let title = self.pane_title(pane);
        let room = (menu.left() - head.left() - 14.0).max(0.0);
        let font = theme::font(size::TAB);
        let mut shown = title.clone();
        while shown.chars().count() > 4 && text_width(ui, &shown, &font) > room {
            shown = shown.chars().take(shown.chars().count().saturating_sub(2)).collect::<String>().trim_end().to_owned();
            if !shown.ends_with('\u{2026}') {
                shown.push('\u{2026}');
            }
            shown = shown.replace("\u{2026}\u{2026}", "\u{2026}");
        }
        ui.painter().text(pos2(head.left() + 10.0, head.center().y), Align2::LEFT_CENTER, &shown, font, t.text);
        let title_rect = Rect::from_min_max(head.min, pos2(menu.left() - 2.0, head.max.y));
        let resp = ui.interact(title_rect, ui.scope_id().with(("pane_title", pane.word())), Sense::click_and_drag());
        widgets::name_button(&resp, true, &title);
        self.note(format!("pane.{}.title", pane.word()), title_rect, true);
        self.title_gesture(ui, &resp, Window::Pane(pane), whole);
        // The docking menu.
        let resp = ui.interact(menu, ui.scope_id().with(("pane_menu", pane.word())), Sense::click());
        let words = format!("{} options", pane.title());
        widgets::name_button(&resp, true, &words);
        paint_button_bg(ui, menu, &resp, true, false, t, 3);
        for dx in [-4.5, 0.0, 4.5] {
            ui.painter().circle_filled(menu.center() + vec2(dx, 0.0), 1.4, t.text_dim);
        }
        self.note(format!("pane.{}.menu", pane.word()), menu, true);
        self.ui.panes.buttons.push((pane, resp.id));
        self.pane_menu(&resp.screen_tip(words), pane);
        // The close button, an X drawn in code.
        let resp = ui.interact(close, ui.scope_id().with(("pane_close", pane.word())), Sense::click());
        let words = format!("Close {}", pane.title());
        widgets::name_button(&resp, true, &words);
        paint_button_bg(ui, close, &resp, true, false, t, 3);
        let (c, r) = (close.center(), 4.5);
        let stroke = Stroke::new(1.3, t.text);
        ui.painter().line_segment([c + vec2(-r, -r), c + vec2(r, r)], stroke);
        ui.painter().line_segment([c + vec2(-r, r), c + vec2(r, -r)], stroke);
        self.note(format!("pane.{}.close", pane.word()), close, true);
        if resp.screen_tip(words).clicked() {
            let _ = self.execute("window.pane", &serde_json::json!({ "pane": pane.word(), "shown": false }));
        }
    }

    /// What the title of a pane says: its name, and for Size & Position the name of the shape selected.
    fn pane_title(&mut self, pane: Pane) -> String {
        match pane {
            Pane::SizePosition => self.size_position_title(),
            Pane::ShapeData => self.shape_data_title(),
            Pane::Compare => self.compare_title(),
            other => other.title().to_owned(),
        }
    }

    /// The menu of a pane's header: share a space with another pane, take a space of its own, move the space up or down.
    fn pane_menu(&mut self, resp: &egui::Response, pane: Pane) {
        let t = Tokens::get(&resp.ctx);
        let mut chosen: Option<Choice> = None;
        // The External Data window's own rows (`external_data/menu.rs`), over the rows of every pane and, for Close, under them.
        let mut data: Option<Value> = None;
        egui::Popup::menu(resp).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
            ui.set_width(210.0);
            if pane == Pane::ExternalData {
                data = self.external_data_dock_rows(ui, &t);
                ui.separator();
            }
            let layout = self.ui.panes.spaces.clone();
            let shared = layout.iter().find(|s| s.panes.contains(&pane)).is_some_and(|s| s.panes.len() > 1);
            let floating = self.ui.panes.floats.is_floating(Window::Pane(pane));
            // Float Window, or Dock Window for a pane that floats (`inner_window.rs`).
            if Window::Pane(pane).can_float() {
                let (name, words) = if floating { ("pane.menu.dock", "Dock Window") } else { ("pane.menu.float", "Float Window") };
                if self.pane_menu_row(ui, &t, name, words, true) {
                    chosen = Some(Choice::Float(!floating));
                }
                ui.separator();
            }
            let others: Vec<Pane> = Pane::ALL.into_iter().filter(|p| *p != pane && self.ui.panes.is_docked(*p)).collect();
            for other in others {
                let words = format!("Share a space with {}", other.title());
                if self.pane_menu_row(ui, &t, &format!("pane.menu.share.{}", other.word()), &words, true) {
                    chosen = Some(Choice::Share(other));
                }
            }
            if self.pane_menu_row(ui, &t, "pane.menu.own", "Take a space of its own", shared) {
                chosen = Some(Choice::Own);
            }
            let at = layout.iter().position(|s| s.panes.contains(&pane));
            if self.pane_menu_row(ui, &t, "pane.menu.up", "Move the space up", at.is_some_and(|at| at > 0)) {
                chosen = Some(Choice::Up);
            }
            if self.pane_menu_row(ui, &t, "pane.menu.down", "Move the space down", at.is_some_and(|at| at + 1 < layout.len())) {
                chosen = Some(Choice::Down);
            }
            if pane == Pane::ExternalData {
                ui.separator();
                let close = self.external_data_close_row(ui, &t);
                data = data.take().or(close);
            }
        });
        if let Some(params) = data {
            // The rows of the menu send what the command takes.
            let _ = self.execute("window.externalData", &params);
        }
        let sent = match chosen {
            Some(Choice::Share(other)) => Some(("window.paneDock", serde_json::json!({ "pane": pane.word(), "with": other.word() }))),
            Some(Choice::Own) => Some(("window.paneDock", serde_json::json!({ "pane": pane.word() }))),
            Some(Choice::Float(on)) => Some(("window.paneFloat", serde_json::json!({ "pane": pane.word(), "floating": on }))),
            Some(Choice::Up) => Some(("window.paneMove", serde_json::json!({ "pane": pane.word(), "up": true }))),
            Some(Choice::Down) => Some(("window.paneMove", serde_json::json!({ "pane": pane.word(), "up": false }))),
            None => None,
        };
        if let Some((id, args)) = sent {
            let _ = self.execute(id, &args);
        }
    }

    fn pane_menu_row(&mut self, ui: &mut Ui, t: &Tokens, name: &str, label: &str, enabled: bool) -> bool {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_button(&resp, enabled, label);
        if enabled && std::mem::take(&mut self.ui.panes.focus_menu) {
            resp.request_focus();
        }
        paint_button_bg(ui, rect, &resp, enabled, false, t, 3);
        ui.painter().text(pos2(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, label, theme::font(size::LABEL), label_colour(t, enabled));
        self.note(name.to_owned(), rect, enabled);
        resp.clicked() && enabled
    }

    /// The tabs along the bottom of a space that holds several panes.
    fn pane_tabs(&mut self, ui: &mut Ui, t: &Tokens, index: usize, space: &Space, row: Rect) {
        ui.painter().rect_filled(row, 0.0, t.panel_header_fill);
        ui.painter().hline(row.x_range(), row.top(), Stroke::new(1.0, t.separator));
        let each = row.width() / space.panes.len() as f32;
        for (n, pane) in space.panes.iter().enumerate() {
            let r = Rect::from_min_size(pos2(row.left() + each * n as f32, row.top() + 1.0), vec2(each, row.height() - 1.0));
            let resp = ui.interact(r, ui.scope_id().with(("pane_tab", index, pane.word())), Sense::click());
            let active = n == space.active;
            widgets::name_toggle(&resp, true, active, pane.title());
            let round = CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 };
            if active {
                ui.painter().rect_filled(r.shrink2(vec2(2.0, 0.0)), round, t.panel_fill);
                ui.painter().rect_stroke(r.shrink2(vec2(2.0, 0.0)), round, Stroke::new(1.0, t.ribbon_border), egui::StrokeKind::Inside);
            } else if resp.hovered() {
                ui.painter().rect_filled(r.shrink2(vec2(2.0, 0.0)), round, t.hover);
            }
            let clip = ui.painter().with_clip_rect(r.shrink2(vec2(6.0, 0.0)));
            clip.text(r.center(), Align2::CENTER_CENTER, pane.title(), theme::font(size::LABEL), if active { t.text } else { t.text_dim });
            self.note(format!("pane.tab.{}", pane.word()), r, true);
            if resp.clicked() && n != space.active {
                let _ = self.execute("window.paneTab", &serde_json::json!({ "pane": pane.word() }));
            }
        }
    }

    /// A drawing replaced the open one (an opened file, a new drawing): the edits that wait are dropped and every cache that was kept for a revision of the old
    /// drawing is forgotten, and the generation moves so that none of them is found again. **A session that is opened starts at revision 1 again**, so a cache
    /// keyed by the revision alone would show the old drawing's numbers for the new one until the first edit. What was asked of the old drawing is let go
    /// too: the questions, cards, dialogs and choosers (`forget_what_was_asked_of_the_old_drawing`).
    pub(crate) fn drawing_replaced(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        self.retire_recovery();
        self.ui.generation = self.ui.generation.wrapping_add(1);
        // The drawing's other views were of the one that is gone: the view in front stays, as the only one (`drawing_views.rs`).
        self.close_other_views();
        self.close_wizard();
        // A new or an opened drawing closes stencils: the sessions that draw their tiles must not keep their models alive.
        self.ui.stencils.forget_scratch();
        self.ui.new_page.initial_blank = None;
        self.forget_what_was_asked_of_the_old_drawing();
        self.ui.break_master = None;
        // The card of an import was about the drawing that is gone.
        self.forget_import_note();
        self.forget_edits();
        self.ui.panes.size = Default::default();
        self.ui.panes.pan_zoom.forget_picture();
        self.ui.panes.explorer.forget_tree();
        self.forget_shape_data_pane();
        self.forget_data_sets_pane();
        self.forget_alt_pane();
        self.forget_access_pane();
        self.forget_issues_pane();
        self.forget_data_fields_pane();
        self.ui.format.forget_looks();
        // The sheets open were the old drawing's (`sheet.rs`).
        self.forget_sheets();
        // A copy's name was the old drawing's (`recent_menu.rs`).
        self.recent_menu.named_copy(None);
    }

    /// The window state's word for the panes.
    pub(crate) fn panes_state(&self) -> Value {
        serde_json::json!(self.ui.panes.layout())
    }

    /// A check box of the View tab's Task Panes menu or the Developer tab: whether the pane its command names is open.
    pub(crate) fn pane_checked(&self, args: &str) -> bool {
        serde_json::from_str::<Value>(args)
            .ok()
            .and_then(|v| v.get("pane").and_then(Value::as_str).and_then(Pane::from_name))
            .is_some_and(|pane| self.ui.panes.is_open(pane))
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/panes/tests.rs"]
mod tests;
