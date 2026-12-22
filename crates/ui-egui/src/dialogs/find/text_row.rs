//! One text box row of the Find or Replace dialog: its caption, box, earlier entries and keys.

use egui::{Key, RichText, Ui, vec2};

use super::{Action, FIELD_CHARS};
use crate::window::theme::{self, Tokens, size};
use diacraft_engine::shown;

/// One text box row: its caption, element name, text, earlier entries, focus, dialog action and close flag.
pub(super) struct TextRow<'a> {
    pub(super) caption: &'a str,
    pub(super) name: &'a str,
    pub(super) text: &'a mut String,
    pub(super) history: &'a [String],
    pub(super) focus: bool,
    pub(super) action: &'a mut Option<Action>,
    pub(super) close: &'a mut bool,
}

/// A caption, a box with a button for the earlier entries: Enter in the box is Find Next, and Escape closes the dialog.
pub(super) fn text_row(ui: &mut Ui, t: &Tokens, row: TextRow<'_>, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let TextRow { caption, name, text, history, focus, action, close } = row;
    ui.horizontal(|ui| {
        ui.add_sized(vec2(80.0, 20.0), egui::Label::new(RichText::new(caption).font(theme::font(size::LABEL)).color(t.text)));
        let edit = ui.add(egui::TextEdit::singleline(text).desired_width(200.0).char_limit(FIELD_CHARS).font(theme::font(size::LABEL)));
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, name));
        seen.push((name.to_owned(), edit.rect, true));
        if focus {
            edit.request_focus();
        }
        if edit.lost_focus() {
            let (enter, escape) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
            if escape {
                *close = true;
            } else if enter && name == "find.what" {
                *action = Some(Action::Next);
                edit.request_focus();
            }
        }
        let (rect, button) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::click());
        if button.hovered() {
            ui.painter().rect_filled(rect, 3.0, t.hover);
        }
        crate::window::icons::chevron(ui.painter(), rect.center(), 3.5, t.text_dim);
        button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Earlier entries"));
        seen.push((format!("{name}.earlier"), rect, true));
        egui::Popup::menu(&button).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
            if history.is_empty() {
                ui.label(RichText::new("Nothing earlier").font(theme::font(size::LABEL)).color(t.text_dim));
            }
            for (i, entry) in history.iter().enumerate() {
                let item = ui.button(RichText::new(shown(entry, 40)).font(theme::font(size::LABEL)));
                seen.push((format!("{name}.history.{i}"), item.rect, true));
                if item.clicked() {
                    text.clone_from(entry);
                }
            }
        });
    });
}
