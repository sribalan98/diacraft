//! The Customize Status Bar menu: a right click anywhere on the status bar
//! opens it, with fifteen items in the order, each ticked or clear, and a value at the right of some.
//!
//! `docs/commands/window.md` says what each item covers and how the choice is kept: one of the person's
//! settings (`StatusBarPrefs`), never the drawing's. A click on an item turns it (`window.statusBar`) and the menu stays open
//! Escape or a click outside it closes it. Length takes the place of Width and Height while a 1-D shape is selected
//! Permissions and Upload Status show nothing on the bar, and View Shortcuts is the Presentation Mode
//! button alone. The menu of the Switch Windows button is here too.

mod status_bar_prefs;
mod status_item;

pub(crate) use status_bar_prefs::StatusBarPrefs;
pub(crate) use status_item::StatusItem;

use egui::{Align2, Rect, Response, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// The title of the menu.
pub const TITLE: &str = "Customize Status Bar";

/// What the Macro Recording item says: DiaCraft records no macros.
const NOT_RECORDING: &str = "Not Recording";

/// What the Permissions item says: DiaCraft restricts no drawing.
const PERMISSIONS_OFF: &str = "Off";

/// The height of a row of the menu, and its width.
const ROW: f32 = 24.0;
const MENU_W: f32 = 290.0;

/// The room at a row's left for its check mark.
const MARK: f32 = 28.0;

/// The least and most the Switch Windows menu is wide: a long file name ends in an ellipsis.
const SWITCH_MIN_W: f32 = 180.0;
const SWITCH_MAX_W: f32 = 320.0;

impl DiacraftApp {
    /// Which items of the status bar's menu are ticked: the person's settings, or the window's own when it has none.
    pub(crate) fn status_bar_prefs(&self) -> StatusBarPrefs {
        self.prefs().map_or(self.ui.status_bar, |profile| profile.get().interface.status_bar)
    }

    /// Ticks `item`, or clears it, or with no `on` turns it: one of the person's settings, saved shortly after and when the window closes, and nothing of
    /// the drawing (`window.statusBar`).
    pub(crate) fn turn_status_item(&mut self, item: StatusItem, on: Option<bool>) {
        let on = on.unwrap_or(!self.status_bar_prefs().shown(item));
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.status_bar.set(item, on));
            }
            None => self.ui.status_bar.set(item, on),
        }
    }

    /// Which page of how many the drawing area shows, counting from 1 in the order of the tabs, without choosing the page as `DiacraftApp::page_position` does.
    fn page_of_pages(&self) -> Option<(usize, usize)> {
        let doc = self.session().document()?;
        let order = crate::window::page_tabs::tab_order(doc);
        let current = self.ui.page.filter(|p| doc.page(*p).is_some()).or_else(|| order.first().map(|(id, _)| *id))?;
        let n = order.iter().position(|(id, _)| *id == current).map_or(1, |i| i.saturating_add(1));
        Some((n, order.len()))
    }

    /// The value the menu shows at the right of `item`: the page number, a selected 1-D shape's length, the language, the permissions, the
    /// recorder and the zoom.
    pub(crate) fn status_value(&self, item: StatusItem) -> Option<String> {
        match item {
            StatusItem::PageNumber => self.page_of_pages().map(|(n, of)| format!("{n} of {of}")),
            StatusItem::Length => self.selected_length(),
            StatusItem::Language => self.status_language(),
            StatusItem::MacroRecording => Some(NOT_RECORDING.to_owned()),
            StatusItem::Permissions => Some(PERMISSIONS_OFF.to_owned()),
            StatusItem::Zoom => Some(format!("{:.0}%", self.zoom() * 100.0)),
            _ => None,
        }
    }

    /// What the window's state says of the bar (`statusBar`): the menu's items in order, each with its key, its name, whether it is ticked, and its value.
    pub(crate) fn status_bar_state(&self) -> Value {
        let prefs = self.status_bar_prefs();
        let items: Vec<Value> = StatusItem::ALL
            .into_iter()
            .map(|item| {
                json!({
                    "item": item.key(),
                    "label": item.label(),
                    "shown": prefs.shown(item),
                    "value": self.status_value(item),
                })
            })
            .collect();
        Value::Array(items)
    }

    /// The Customize Status Bar menu: opened by a right click anywhere on `bar` (the status bar's place, under no other layer), and drawn at the pointer,
    /// upward where it fits. An item chosen runs `window.statusBar`, and the menu stays open until Escape or a click outside it.
    pub(crate) fn status_menu(&mut self, ui: &Ui, t: &Tokens, bar: Rect) {
        let ctx = ui.ctx().clone();
        let id = egui::Id::unique("status_bar.customize");
        let pressed = ui.input(|i| i.pointer.secondary_clicked()) && ctx.rect_contains_pointer(ui.layer_id(), bar);
        let mut chosen: Option<(StatusItem, bool)> = None;
        egui::Popup::new(id, ctx, egui::PopupAnchor::PointerFixed, ui.layer_id())
            .kind(egui::PopupKind::Menu)
            .layout(egui::Layout::top_down_justified(egui::Align::Min))
            .style(egui::containers::menu::menu_style)
            .align(egui::RectAlign::TOP_START)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .accessible_name(TITLE)
            .open_memory(pressed.then_some(egui::SetOpenCommand::Bool(true)))
            .show(|ui| {
                // As wide as its rows, and as tall as the window lets a menu be: a short window scrolls it (`menu_scroll`).
                let width = MENU_W.min((ui.ctx().content_rect().width() - 16.0).max(160.0));
                widgets::menu_scroll::tall_menu(ui, t, width, |ui| {
                    self.status_menu_title(ui, t);
                    let prefs = self.status_bar_prefs();
                    for item in StatusItem::ALL {
                        let on = prefs.shown(item);
                        if self.status_menu_row(ui, t, item, on).clicked() {
                            chosen = Some((item, on));
                        }
                    }
                });
            });
        if let Some((item, on)) = chosen
            && let Err(e) = self.execute("window.statusBar", &json!({ "item": item.key(), "shown": !on }))
        {
            self.set_notice(&e.to_string());
        }
    }

    /// The menu's title, over its items.
    fn status_menu_title(&mut self, ui: &mut Ui, t: &Tokens) {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        resp.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, TITLE));
        ui.painter().text(pos2(rect.left() + 8.0, rect.center().y), Align2::LEFT_CENTER, TITLE, theme::font(size::LABEL), t.text_dim);
        ui.painter().hline(rect.left() + 6.0..=rect.right() - 6.0, rect.bottom() - 1.0, Stroke::new(1.0, t.separator));
        self.note("status.menu.title", rect, false);
    }

    /// A row of the menu: a check mark while `item` is ticked (`on`), its name, and its value at the right.
    fn status_menu_row(&mut self, ui: &mut Ui, t: &Tokens, item: StatusItem, on: bool) -> Response {
        let value = self.status_value(item);
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        resp.widget_info(|| {
            let mut info = WidgetInfo::selected(egui::Role::CheckBox, true, on, item.label());
            info.current_text_value.clone_from(&value);
            info
        });
        paint_button_bg(ui, rect, &resp, true, false, t, 3);
        let painter = ui.painter();
        if on {
            paint_tick(painter, rect, t);
        }
        let font = theme::font(size::LABEL);
        let ink = label_colour(t, true);
        let name_w = widgets::text_width(ui, item.label(), &font);
        painter.text(pos2(rect.left() + MARK, rect.center().y), Align2::LEFT_CENTER, item.label(), font.clone(), ink);
        if let Some(value) = &value {
            // The value takes the room right of the name, and gives up its start before it would run over the name.
            let room = rect.right() - 10.0 - (rect.left() + MARK + name_w + 16.0);
            let shown = crate::window::status_bar::elided(ui, value, &font, t.text_dim, room);
            let at = pos2(rect.right() - 10.0 - shown.size().x, rect.center().y - shown.size().y * 0.5);
            ui.painter().galley(at, shown, t.text_dim);
        }
        self.note(format!("status.menu.{}", item.key()), rect, true);
        resp
    }

    /// The rows of the Switch Windows menu: one for each window of the drawing in the order they were opened, the one in front marked, and Close Window
    /// after them, which waits while the drawing has one window. A press on a window's row brings it to the front, and the menu closes, as a press on a row of a menu does.
    pub(crate) fn switch_windows_rows(&mut self, ui: &mut Ui, t: &Tokens) {
        let rows = self.view_rows();
        let several = rows.len() > 1;
        for row in &rows {
            // With one window the row has the name it always had; with several each has the number of its window.
            let element = if several { format!("status.switch_windows.window.{}", row.id) } else { "status.switch_windows.window".to_owned() };
            if self.switch_windows_row(ui, t, &row.title, row.active, &element) {
                self.show_view_of_row(row.id);
            }
        }
        ui.separator();
        if self.close_window_row(ui, t) {
            self.close_view_of_menu();
        }
    }

    /// One row of the Switch Windows menu, named `name` and marked when `ticked`, drawn as the element `element`. → whether it was pressed.
    fn switch_windows_row(&mut self, ui: &mut Ui, t: &Tokens, name: &str, ticked: bool, element: &str) -> bool {
        let font = theme::font(size::LABEL);
        let width = (MARK + widgets::text_width(ui, name, &font) + 24.0).clamp(SWITCH_MIN_W, SWITCH_MAX_W);
        let (rect, resp) = ui.allocate_exact_size(vec2(width, ROW), Sense::click());
        resp.widget_info(|| WidgetInfo::selected(egui::Role::CheckBox, true, ticked, name));
        paint_button_bg(ui, rect, &resp, true, false, t, 3);
        if ticked {
            paint_tick(ui.painter(), rect, t);
        }
        let shown = crate::window::status_bar::elided(ui, name, &font, label_colour(t, true), rect.right() - 10.0 - (rect.left() + MARK));
        let at = pos2(rect.left() + MARK, rect.center().y - shown.size().y * 0.5);
        ui.painter().galley(at, shown, label_colour(t, true));
        self.note(element.to_owned(), rect, true);
        resp.clicked()
    }

    /// The last row of the menu, Close Window (DiaCraft's own): quiet while the drawing has one window. → whether it was pressed.
    fn close_window_row(&mut self, ui: &mut Ui, t: &Tokens) -> bool {
        const LABEL: &str = "Close Window";
        let enabled = self.command_enabled("window.closeView").is_ok();
        let font = theme::font(size::LABEL);
        let (rect, resp) = ui.allocate_exact_size(vec2(SWITCH_MIN_W, ROW), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_button(&resp, enabled, LABEL);
        paint_button_bg(ui, rect, &resp, enabled, false, t, 3);
        ui.painter().text(pos2(rect.left() + MARK, rect.center().y), Align2::LEFT_CENTER, LABEL, font, label_colour(t, enabled));
        self.note("status.close_window".to_owned(), rect, enabled);
        resp.clicked() && enabled
    }
}

/// The check mark at the left of the menu's row `rect`.
fn paint_tick(painter: &egui::Painter, rect: Rect, t: &Tokens) {
    let c = pos2(rect.left() + MARK / 2.0, rect.center().y);
    painter.line_segment([c + vec2(-4.0, 0.0), c + vec2(-1.0, 3.0)], Stroke::new(1.5, t.accent));
    painter.line_segment([c + vec2(-1.0, 3.0), c + vec2(5.0, -4.0)], Stroke::new(1.5, t.accent));
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/status_menu/tests.rs"]
mod tests;
