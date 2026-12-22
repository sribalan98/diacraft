//! The right-click menu of an open text: where it is asked for, what keeps the words selected, and what Paste does in it.
//!
//! A right click on the text that is open, or Shift+F10 or the Menu key while it is, opens the drawing's popup with the rows of `spec::TEXT_MENU`; a right click elsewhere on the drawing
//! opens the menu of that place, as without a box. The box stays open and keeps its words selected: a right press on them leaves them, one elsewhere in the text moves the caret there,
//! and the box gives the keyboard to the menu while it is up. The mini toolbar of the words opens with the menu a right click opens (`mini_toolbar.rs`).

use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{Context, Galley, Id, Key, LayerId, Modifiers, Order, PointerButton, Pos2, Rect, Response, Ui, ViewportCommand};

use crate::app::DiacraftApp;
use crate::ribbon::spec::Ctl;

impl DiacraftApp {
    /// Whether the drawing's popup shows the menu of the open text.
    pub(crate) fn text_menu_shown(&self) -> bool {
        self.ui.edit.text_menu && self.ui.edit.editing_text()
    }

    /// Whether the menu of the open text is up: it has the keyboard, and Escape is its.
    pub(in crate::edit) fn text_menu_up(&self, ctx: &Context) -> bool {
        self.text_menu_shown() && egui::Popup::is_any_open(ctx)
    }

    /// Looks for the click or the key that asks for the menu of the open text, once the box has been drawn. `drawing` is the drawing area's response.
    pub(in crate::edit) fn text_menu_input(&mut self, ctx: &Context, drawing: &Response) {
        if self.ui.edit.key_menu.is_none() && !egui::Popup::is_any_open(ctx) {
            self.ui.edit.text_menu = false;
        }
        let Some(rect) = self.text_box_rect() else { return };
        let click = ctx
            .input(|i| i.pointer.secondary_clicked().then(|| i.pointer.interact_pos()).flatten())
            .filter(|at| rect.contains(*at) && on_the_text(ctx, *at));
        if let Some(at) = click {
            self.ui.edit.text_menu = true;
            self.ui.edit.text_asked = true;
            self.ask_menu_at(drawing, at);
            return;
        }
        if drawing.secondary_clicked() {
            self.ui.edit.text_menu = false;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F10) || i.consume_key(Modifiers::NONE, Key::Menu)) {
            let at = self.edited_text_caret().map_or_else(|| rect.center(), |caret| caret.left_bottom());
            self.ui.edit.text_menu = true;
            self.ask_menu_at(drawing, at);
        }
    }

    /// The place at the top of the open text's menu for the rows of one word, above `spec::TEXT_MENU`: those of the marked word the right press was on, or of the one at
    /// the box's caret for the keyboard (`proof/menu.rs`). The menu asks the clipboard for its formats for Paste.
    pub(crate) fn text_menu_word_rows(&mut self, ui: &mut Ui) {
        self.keep_text_paste_probe(ui.ctx());
        self.spelling_menu_rows(ui);
    }

    /// The verdict of the open text's Paste, which pastes into the box: a window can ask for the system clipboard's words, and a browser gives them to the paste key alone.
    /// `None` for every other row, and for Paste in the drawing's menus.
    pub(crate) fn text_menu_verdict(&self, ctl: &Ctl) -> Option<Result<(), String>> {
        if !(self.text_menu_shown() && ctl.id == "CanvasPaste") {
            return None;
        }
        Some(if cfg!(target_arch = "wasm32") {
            Err("a browser gives its clipboard to the paste key only: press Ctrl+V in the text".to_owned())
        } else {
            self.text_paste_verdict().unwrap_or(Ok(()))
        })
    }

    /// Runs the open text's Paste, which asks for the paste the box's own key would get. → whether `ctl` was that row.
    pub(crate) fn text_menu_run(&mut self, ctx: &Context, ctl: &Ctl) -> bool {
        let ours = self.text_menu_verdict(ctl).is_some();
        if ours {
            ctx.send_viewport_cmd(ViewportCommand::RequestPaste);
        }
        ours
    }
}

/// The id of the area the text box is drawn in.
pub(crate) fn text_area_id() -> Id {
    Id::unique("shape_text_area")
}

/// Whether the point `at` of the screen is on the drawing or on the box, and not on something floating over them (a menu, a palette, the mini toolbar).
fn on_the_text(ctx: &Context, at: Pos2) -> bool {
    ctx.layer_id_at(at).is_none_or(|layer| layer.order == Order::Background || layer == LayerId::new(Order::Foreground, text_area_id()))
}

/// The selection a right press of this frame leaves in the box: the characters selected, where the press is on them, and else the caret at the press. egui's box moves its caret to a press of
/// any button, and tells it only while it has the keyboard, which an open menu takes from it. `shown` is the layout of the words and where its origin is on the screen, `rect` the box.
pub(in crate::edit) fn selection_after_right_press(
    ctx: &Context,
    rect: Option<Rect>,
    shown: Option<(&Galley, Pos2)>,
    selection: Option<(usize, usize)>,
) -> Option<(usize, usize)> {
    let press = ctx.input(|i| i.pointer.button_pressed(PointerButton::Secondary).then(|| i.pointer.interact_pos()).flatten())?;
    let (galley, origin) = shown.filter(|_| rect.is_some_and(|rect| rect.contains(press)) && on_the_text(ctx, press))?;
    let at = galley.cursor_from_pos(press - origin).index.0;
    Some(selection.filter(|(from, to)| from < to && (*from..=*to).contains(&at)).unwrap_or((at, at)))
}

/// Selects the characters `from..to` of the box `field` again, where its caret is not on them already.
pub(in crate::edit) fn select_again(ctx: &Context, field: Id, (from, to): (usize, usize)) {
    let mut state = TextEditState::load(ctx, field).unwrap_or_default();
    let kept = state.cursor.char_range().is_some_and(|range| {
        let [a, b] = range.sorted_cursors();
        (a.index.0, b.index.0) == (from, to)
    });
    if !kept {
        state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(from), CCursor::new(to))));
        state.store(ctx, field);
    }
}
