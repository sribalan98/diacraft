//! The phases of the Compare dialog: its sections, keys, pressed buttons and note of what it showed.

use egui::{Context, Key, Modifiers, Rect, RichText, TextEdit, Ui, vec2};

use super::ask::Ask;
use super::{Dialog, PATH_MAX, Pressed};
use crate::app::DiacraftApp;
use crate::panes::Pane;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The file row: the drawing to compare it with, and Browse. → whether Browse was pressed.
pub(super) fn compare_file_row(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, Rect, bool)>) -> bool {
    ui.label(RichText::new("Drawing to compare it with").font(theme::font(size::LABEL)).color(t.text_dim));
    let mut browse = false;
    ui.horizontal(|ui| {
        let box_width = (ui.available_width() - 84.0).max(80.0);
        let edit = ui.add(TextEdit::singleline(&mut dialog.other).desired_width(box_width).font(theme::font(size::LABEL)).char_limit(PATH_MAX));
        widgets::name_text_box(&edit, true, "Drawing to compare it with");
        if dialog.fresh {
            edit.request_focus();
            dialog.fresh = false;
        }
        if edit.changed() {
            dialog.message = None;
        }
        seen.push(("compare.other".to_owned(), edit.rect, true));
        let b = ui.add(egui::Button::new(RichText::new("Browse...").font(theme::font(size::LABEL))).min_size(vec2(76.0, 24.0)));
        seen.push(("compare.browse".to_owned(), b.rect, true));
        browse = b.clicked();
    });
    browse
}

/// The words of the two Compare types.
fn compare_type_words(org: bool, newer: bool) -> &'static str {
    match (org, newer) {
        (false, true) => "This drawing is newer: show the changes made to it",
        (false, false) => "This drawing is older: show the changes made to the other drawing",
        (true, true) => "My drawing is newer. Show a report of the changes I've made to my drawing.",
        (true, false) => "My drawing is older. Show a report of the changes made to the other drawing.",
    }
}

/// The compare type: the two choices, with their words.
pub(super) fn compare_type(ui: &mut Ui, t: &Tokens, dialog: &mut Dialog, seen: &mut Vec<(String, Rect, bool)>) {
    ui.add_space(6.0);
    ui.label(RichText::new("Compare type").font(theme::font(size::LABEL)).color(t.text_dim));
    for (newer, key) in [(true, "compare.newer"), (false, "compare.older")] {
        let words = compare_type_words(dialog.org, newer);
        let r = ui.radio(dialog.newer == newer, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
        seen.push((key.to_owned(), r.rect, true));
        if r.clicked() {
            dialog.newer = newer;
        }
    }
}

/// The message of a refusal, and the OK and Cancel buttons.
pub(super) fn compare_message_and_buttons(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &Dialog,
    seen: &mut Vec<(String, Rect, bool)>,
    busy: bool,
    pressed: &mut Pressed,
) {
    ui.add_space(4.0);
    if let Some(message) = &dialog.message {
        let said = ui.add(egui::Label::new(RichText::new(message).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("compare.message".to_owned(), said.rect, true));
        ui.add_space(4.0);
    }
    ui.horizontal(|ui| {
        // The dialog's help button and F1 open the topic's section on the dialog (`help/context.rs`).
        crate::window::widgets::dialog_help(ui, "compare", None);
        for (label, key, primary) in [("OK", "compare.ok", true), ("Cancel", "compare.cancel", false)] {
            let enabled = !primary || !busy;
            let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, enabled));
            if b.clicked() {
                if primary { pressed.ok = true } else { pressed.cancel = true }
            }
        }
    });
}

/// The dialog's keys: Escape is Cancel and Enter is OK while no menu is open.
pub(super) fn compare_keys(ctx: &Context, pressed: &mut Pressed) {
    if !egui::Popup::is_any_open(ctx) {
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            pressed.cancel = true;
        }
        if crate::window::widgets::take_default_enter(ctx) {
            pressed.ok = true;
        }
    }
}

/// Whether Cancel was pressed: the dialog closes, and the comparison its OK asked for is let go.
pub(super) fn compare_cancel(app: &mut DiacraftApp, pressed: &Pressed) -> bool {
    if pressed.cancel {
        app.let_comparison_go(|ask| ask.of_dialog);
    }
    pressed.cancel
}

/// Browse: asks the next frame for the chooser of the other drawing.
pub(super) fn compare_browse(app: &mut DiacraftApp, pressed: &Pressed) {
    if pressed.browse {
        app.ui.compare.want_browse = true;
    }
}

/// OK: asks for the comparison, or says the drawing to compare it with is missing.
pub(super) fn compare_ok(app: &mut DiacraftApp, dialog: &mut Dialog, pressed: &Pressed, busy: bool) {
    if pressed.ok && !busy {
        if dialog.other.trim().is_empty() {
            dialog.message = Some("Choose the drawing to compare it with.".to_owned());
        } else {
            let open = app.pane_open(Pane::Compare);
            app.ui.compare.pending = Some(Ask { of_dialog: true, ..Ask::new(dialog.org, dialog.other.trim(), dialog.newer, None, open) });
        }
    }
}
