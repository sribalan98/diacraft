//! The Edit Formula card's sections.

use egui::{Context, Key, Modifiers, Rect, RichText, Role, TextBuffer, TextEdit, Ui, WidgetInfo, vec2};

use super::super::cell;
use super::super::edit::{EditState, MAX_EDIT_CHARS, edit_id};
use super::fault_layout;
use crate::window::theme::{self, Tokens, size};

/// Ctrl+Enter is OK and Escape is Cancel, taken before the text box can see them: Enter in the box is a line.
pub(super) fn formula_card_keys(ctx: &Context) -> (bool, bool) {
    let (mut ok, mut cancel) = (false, false);
    ctx.input_mut(|i| {
        ok = i.consume_key(Modifiers::COMMAND, Key::Enter);
        cancel = i.consume_key(Modifiers::NONE, Key::Escape);
    });
    (ok, cancel)
}

/// The formula's own text area, its focus and what it notes as drawn.
pub(super) fn formula_text(
    ui: &mut Ui,
    t: &Tokens,
    ctx: &Context,
    edit: &mut EditState,
    width: f32,
    text_h: f32,
    seen: &mut Vec<(String, Rect, bool)>,
) {
    let rows = ((text_h / 16.0) as usize).clamp(3, 10);
    let id = edit_id();
    if edit.fresh {
        let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
        let end = edit.text.chars().count();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(end))));
        state.store(ctx, id);
        edit.fresh = false;
        ctx.memory_mut(|m| m.request_focus(id));
    } else if ctx.memory(|m| m.focused().is_none()) {
        // The card is modal: the text box has the keyboard unless a button of the card has it (Tab moves there).
        ctx.memory_mut(|m| m.request_focus(id));
    }
    let font = cell::font();
    let fault = edit.fault.as_ref().map(|f| (f.start, f.end));
    let (ink, error) = (t.text, t.sheet_error);
    let layout_font = font.clone();
    let mut layouter = move |ui: &Ui, buf: &dyn TextBuffer, wrap: f32| fault_layout(ui, buf.as_str(), wrap, (&layout_font, ink, error), fault);
    egui::ScrollArea::vertical().id_salt("sheet_formula_text").max_height(text_h).auto_shrink([false, true]).show(ui, |ui| {
        let out = TextEdit::multiline(&mut edit.text)
            .id(id)
            .font(font.clone())
            .text_color(ink)
            .desired_width(width - 8.0)
            .desired_rows(rows)
            .char_limit(MAX_EDIT_CHARS)
            .layouter(&mut layouter)
            .show(ui);
        out.response.response.widget_info(|| WidgetInfo::labeled(Role::MultilineTextInput, true, "Formula"));
        seen.push(("sheet.card.formula.text".to_owned(), out.response.response.rect.intersect(ui.clip_rect()), true));
        if out.response.response.changed() {
            edit.text_changed();
        }
    });
}

/// What is wrong with a refused text is said once: the value the text works out to waits until the text is right.
pub(super) fn formula_problem(ui: &mut Ui, t: &Tokens, edit: &EditState, seen: &mut Vec<(String, Rect, bool)>) {
    let problem = edit.refusal.as_ref().map(|r| edit.fault.as_ref().map_or_else(|| r.clone(), |f| f.words.clone()));
    if let Some(words) = problem {
        let label = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.sheet_error)).wrap());
        seen.push(("sheet.card.formula.words".to_owned(), label.rect, false));
    } else if let Some((words, live)) = super::super::bar::live_text(edit) {
        let label = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(live.colour(t))).truncate());
        seen.push(("sheet.card.formula.value".to_owned(), label.rect, false));
    }
}

/// The card's help, OK and Cancel buttons, with what they note as drawn.
pub(super) fn formula_buttons(ui: &mut Ui, seen: &mut Vec<(String, Rect, bool)>, ok: &mut bool, cancel: &mut bool) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "sheet_formula_card", None);
        let button = ui.add(egui::Button::new(RichText::new("OK").font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
        seen.push(("sheet.card.formula.ok".to_owned(), button.rect, true));
        *ok |= button.clicked();
        let button = ui.add(egui::Button::new(RichText::new("Cancel").font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
        seen.push(("sheet.card.formula.cancel".to_owned(), button.rect, true));
        *cancel |= button.clicked();
    });
}
