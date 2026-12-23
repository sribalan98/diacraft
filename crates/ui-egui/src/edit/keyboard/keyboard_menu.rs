//! Shift+F10 and the Menu key on the drawing: the menu a right click on the first shape selected opens, at the middle of its box, or with nothing selected the empty
//! page's menu at the last press on the drawing area, a little lower, or in the middle of the drawing window when there has been none. They are the drawing's keys, so they stand aside while a
//! text box, a pane, a ribbon control or a dialog has the keyboard (`keys.rs`, `keyboard_taken`). Escape closes the menu as it closes a right click's, and the keyboard is the drawing's again.

use egui::{Context, Id, Key, Modifiers, Pos2, Response, vec2};

use crate::app::DiacraftApp;
use crate::edit::geom::P;

/// How far below the last press on the drawing area the keyboard's menu opens with nothing selected, in logical pixels (27 at 125 %).
const BELOW_LAST_PRESS: f32 = 22.0;

/// A menu asked for at a place of its own, by the keyboard or by a click the drawing area's own response does not see: where on the screen it opens, whether it is still to open, and
/// whether it waits for the next frame.
#[derive(Clone, Copy, Debug)]
pub(in crate::edit) struct KeyMenu {
    at: Pos2,
    fresh: bool,
    after: bool,
}

/// A menu a second right click asked for again: the widget it belongs to, where it opens, whether it is still to open, and whether it waits for the next frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MenuAgain {
    pub(crate) widget: Id,
    pub(crate) at: Pos2,
    pub(crate) fresh: bool,
    pub(crate) after: bool,
}

impl DiacraftApp {
    /// Shift+F10 or the Menu key: asks for the drawing's menu on page `page`. → whether one of the two was pressed.
    pub(in crate::edit) fn run_menu_key(&mut self, ctx: &Context, page: u32) -> bool {
        let pressed = ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F10) || i.consume_key(Modifiers::NONE, Key::Menu));
        if pressed {
            self.ask_drawing_menu(ctx, page);
        }
        pressed
    }

    /// The menu of the first shape selected, as a right click at the middle of its box would open it, or the page's where nothing is selected, at the last press on the drawing area a little
    /// lower, or in the middle of the drawing window when there has been none. A shape that is scrolled off the drawing window has its menu at the window's nearest edge.
    pub(crate) fn ask_drawing_menu(&mut self, ctx: &Context, page: u32) {
        let Some(cx) = self.cx_of(page) else { return };
        self.ensure_scene(page);
        let selected = self.ui.edit.selection.first().copied().filter(|_| self.ui.edit.selection_page == Some(page));
        let first = selected.and_then(|id| self.scene_corners(id).map(|corners| (id, middle(corners))));
        let (hit, at) = match first {
            Some((id, centre)) => (Some(id), cx.screen_at(centre)),
            None => {
                let at = self.ui.edit.last_press.map_or_else(|| cx.area.center(), |p| cx.screen_at(p) + vec2(0.0, BELOW_LAST_PRESS));
                (None, at)
            }
        };
        let at = if at.x.is_finite() && at.y.is_finite() { cx.area.clamp(at) } else { cx.area.center() };
        // What a right click keeps: Paste goes where the menu is, and the menu's rows are about the shape named.
        self.ui.edit.context = Some(cx.page_at(at));
        self.ui.edit.context_hit = hit;
        self.ui.edit.key_menu = Some(KeyMenu { at, fresh: true, after: false });
        ctx.request_repaint();
    }

    /// Asks for the drawing's menu at `at` of the screen, `drawing` being the drawing area's response. A menu that is up is closed by egui on the very click that asks for it again, so
    /// it then opens in the next frame.
    pub(in crate::edit) fn ask_menu_at(&mut self, drawing: &Response, at: Pos2) {
        let after = egui::Popup::is_id_open(&drawing.ctx, egui::Popup::default_response_id(drawing));
        self.ui.edit.key_menu = Some(KeyMenu { at, fresh: true, after });
        drawing.ctx.request_repaint();
    }

    /// The popup of the drawing's menu: a right click's, at the pointer, or the keyboard's, at the place it asked for. `response` is the drawing area's.
    pub(crate) fn drawing_menu_popup<'a>(&mut self, response: &Response) -> egui::Popup<'a> {
        let popup = egui::Popup::context_menu(response);
        // A click takes the menu over: a right click opens it at the pointer, and a left click closes it.
        if response.secondary_clicked() || response.clicked() {
            self.ui.edit.key_menu = None;
        }
        if response.secondary_clicked()
            && egui::Popup::is_id_open(&response.ctx, egui::Popup::default_response_id(response))
            && let Some(at) = response.interact_pointer_pos()
        {
            self.ask_menu_at(response, at);
        }
        let Some(menu) = self.ui.edit.key_menu else { return popup };
        if menu.after {
            self.ui.edit.key_menu = Some(KeyMenu { after: false, ..menu });
            response.ctx.request_repaint();
            return popup;
        }
        if menu.fresh {
            self.ui.edit.key_menu = Some(KeyMenu { fresh: false, ..menu });
            popup.at_position(menu.at).open_memory(Some(egui::SetOpenCommand::Bool(true)))
        } else if egui::Popup::is_id_open(&response.ctx, egui::Popup::default_response_id(response)) {
            popup.at_position(menu.at)
        } else {
            self.ui.edit.key_menu = None;
            popup
        }
    }
}

/// Notes a second right click on `response` while its popup is open, waits one frame, opens the menu again at the new place, and forgets it when it closes.
pub(crate) fn opened_again<'a>(popup: egui::Popup<'a>, response: &egui::Response, menu: &mut Option<MenuAgain>) -> egui::Popup<'a> {
    if response.secondary_clicked()
        && egui::Popup::is_id_open(&response.ctx, egui::Popup::default_response_id(response))
        && let Some(at) = response.interact_pointer_pos()
    {
        *menu = Some(MenuAgain { widget: response.id, at, fresh: true, after: true });
        response.ctx.request_repaint();
    }
    let Some(m) = *menu else { return popup };
    if m.widget != response.id {
        return popup;
    }
    if m.after {
        *menu = Some(MenuAgain { after: false, ..m });
        response.ctx.request_repaint();
        popup
    } else if m.fresh {
        *menu = Some(MenuAgain { fresh: false, ..m });
        popup.at_position(m.at).open_memory(Some(egui::SetOpenCommand::Bool(true)))
    } else if egui::Popup::is_id_open(&response.ctx, egui::Popup::default_response_id(response)) {
        popup.at_position(m.at)
    } else {
        *menu = None;
        popup
    }
}

/// The middle of a box given by its four corners: the middle of a turned box as of a straight one.
fn middle(corners: [P; 4]) -> P {
    let (x, y) = corners.iter().fold((0.0, 0.0), |(x, y), corner| (x + corner.0, y + corner.1));
    (x / 4.0, y / 4.0)
}
