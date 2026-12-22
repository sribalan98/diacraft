//! The sections, keys, notes and apply of the Define Shape Data and Shape Data dialogs.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_engine::draw::shapedata::MAX_FIELDS;
use egui::{Context, Key, Modifiers, RichText, TextEdit, Ui, vec2};

use super::{
    AskDialog, Boxes, DefineDialog, Defines, Draft, Pressed, at_least_one, column_header, column_row, field_boxes, given_name, heading, list_row,
};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};

impl DiacraftApp {
    /// Notes the rects the Define Shape Data dialog drew, for the control channel.
    pub(super) fn note_define_seen(&mut self, seen: Vec<(String, egui::Rect, bool)>) {
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
    }

    /// Puts the dialog back and closes it or applies what OK asked.
    pub(super) fn finish_define_dialog(&mut self, d: DefineDialog, pressed: Pressed) {
        self.ui.shape_data.define = Some(d);
        if pressed.cancel {
            self.close_define_shape_data();
        } else if pressed.ok {
            self.apply_define_shape_data();
        }
    }

    /// Notes the rects the Shape Data card drew, for the control channel.
    pub(super) fn note_ask_seen(&mut self, seen: Vec<(String, egui::Rect, bool)>) {
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
    }

    /// Puts the card back and closes it or applies what OK asked.
    pub(super) fn finish_ask_dialog(&mut self, d: AskDialog, pressed: Pressed) {
        self.ui.shape_data.ask = Some(d);
        if pressed.cancel {
            self.close_ask_data();
        } else if pressed.ok {
            self.apply_ask_data();
        }
    }
}

/// The title, cut to the dialog's width, and the space under it.
pub(super) fn define_title(ui: &mut Ui, t: &Tokens, d: &DefineDialog) {
    let title =
        if d.name.is_empty() { "Define Shape Data".to_owned() } else { format!("Define Shape Data - {}", diacraft_engine::shown(&d.name, 40)) };
    ui.label(RichText::new(title).font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(8.0);
}

/// The Fields heading, developer mode's column headings and the scrolling list of fields.
pub(super) fn define_fields_list(
    ui: &mut Ui,
    t: &Tokens,
    d: &mut DefineDialog,
    developer: bool,
    list_w: f32,
    boxes_h: f32,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) {
    heading(ui, t, "Fields");
    if developer {
        column_header(ui, t, list_w - 8.0, seen);
    }
    // The list takes what the buttons under it, and developer mode's header, leave. It is that tall from the first frame, whatever room the card's
    // last place left it: a list that grew with the card took more frames to settle the fewer buttons stood under it.
    let list_h = boxes_h - if developer { 80.0 } else { 30.0 };
    egui::ScrollArea::vertical().id_salt("define_data_list").min_scrolled_height(list_h).max_height(list_h).auto_shrink([false, false]).show(
        ui,
        |ui| {
            ui.set_width(list_w - 8.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            for (at, draft) in d.drafts.iter().enumerate() {
                let key = format!("data.field.{at}");
                let chosen = at == d.selected;
                let hit = if developer {
                    column_row(ui, t, [&draft.caption(), draft.name.trim(), draft.sort_key.trim()], chosen, key, seen)
                } else {
                    list_row(ui, t, &draft.caption(), chosen, key, seen)
                };
                if hit {
                    d.selected = at;
                }
            }
        },
    );
}

/// New, Delete, Move Up and Move Down under the list.
pub(super) fn define_fields_buttons(
    ui: &mut Ui,
    d: &DefineDialog,
    developer: bool,
    list_w: f32,
    pressed: &mut Pressed,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) {
    // Rows of two buttons, as wide as half the list. Move Up and Move Down are developer mode's.
    let each = ((list_w - 8.0) / 2.0).max(60.0);
    let rows = [[("New", "data.new", 0), ("Delete", "data.delete", 1)], [("Move Up", "data.up", 2), ("Move Down", "data.down", 3)]];
    for row in rows.iter().take(if developer { 2 } else { 1 }) {
        ui.horizontal(|ui| {
            for &(label, key, press) in row {
                let enabled = match press {
                    0 => d.drafts.len() < MAX_FIELDS,
                    1 => at_least_one(d),
                    2 => d.selected > 0,
                    _ => d.selected + 1 < d.drafts.len(),
                };
                let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(each, 24.0)));
                seen.push((key.to_owned(), b.rect, enabled));
                if b.clicked() {
                    match press {
                        0 => pressed.new = true,
                        1 => pressed.delete = true,
                        2 => pressed.up = true,
                        _ => pressed.down = true,
                    }
                }
            }
        });
    }
}

/// The scrolling boxes of the chosen field.
pub(super) fn define_boxes(ui: &mut Ui, t: &Tokens, d: &mut DefineDialog, developer: bool, boxes_h: f32, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let boxes = Boxes { offered: Arc::clone(&d.offered), languages: Arc::clone(&d.languages), developer };
    let selected = d.selected;
    let none = match &d.of {
        Defines::Shape(_) => "This shape has no shape data. New adds a field.",
        Defines::Set(_) => "This set has no fields. New adds a field.",
    };
    egui::ScrollArea::vertical().id_salt("define_data_boxes").max_height(boxes_h).auto_shrink([false, true]).show(ui, |ui| {
        ui.set_width(ui.available_width());
        match d.drafts.get_mut(selected) {
            Some(draft) => field_boxes(ui, t, draft, &boxes, &mut d.language_filter, seen),
            None => {
                ui.label(RichText::new(none).font(theme::font(size::LABEL)).color(t.text_dim));
            }
        }
    });
}

/// The refusal of OK, when there is one.
pub(super) fn define_error(ui: &mut Ui, t: &Tokens, d: &DefineDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    if let Some(error) = &d.error {
        ui.add_space(4.0);
        let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("data.error".to_owned(), said.rect, true));
    }
}

/// Help, OK and Cancel.
pub(super) fn define_buttons(ui: &mut Ui, pressed: &mut Pressed, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "define_shape_data", None);
        for (label, key, ok) in [("OK", "data.ok", true), ("Cancel", "data.cancel", false)] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
                if ok { pressed.ok = true } else { pressed.cancel = true }
            }
        }
    });
}

/// Enter before the modal is OK while no list is open and nothing has the keyboard.
pub(super) fn define_keys_before(ctx: &Context, list_open: bool, pressed: &mut Pressed) {
    if !list_open && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
        pressed.ok = true;
    }
}

/// Escape after the modal is Cancel while no list is open.
pub(super) fn define_keys_after(ctx: &Context, list_open: bool, pressed: &mut Pressed) {
    if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        pressed.cancel = true;
    }
}

/// What New, Delete, Move Up and Move Down change in the draft.
pub(super) fn define_apply_pressed(d: &mut DefineDialog, pressed: &Pressed) {
    // The engine holds at most 512 fields: so does the draft.
    if pressed.new && d.drafts.len() < MAX_FIELDS {
        let mut taken: HashSet<String> = d.drafts.iter().filter_map(|f| f.row.as_deref()).map(str::to_lowercase).collect();
        for made in d.drafts.iter().filter(|f| f.row.is_none()) {
            given_name(made, &mut taken);
        }
        let mut draft = Draft::made(&d.drawing_language);
        draft.label = given_name(&draft, &mut taken);
        d.drafts.push(draft);
        d.selected = d.drafts.len() - 1;
        d.error = None;
    }
    if pressed.delete && d.selected < d.drafts.len() {
        d.drafts.remove(d.selected);
        d.selected = d.selected.min(d.drafts.len().saturating_sub(1));
        d.error = None;
    }
    if (pressed.up && d.selected > 0) || (pressed.down && d.selected + 1 < d.drafts.len()) {
        let to = if pressed.up { d.selected - 1 } else { d.selected + 1 };
        d.drafts.swap(d.selected, to);
        d.selected = to;
        // Every field's sort key is its place: the keys are text, so they are padded to four digits (the dialog's own rule).
        for (n, draft) in d.drafts.iter_mut().enumerate() {
            draft.sort_key = format!("{:04}", n + 1);
        }
        d.error = None;
    }
}

/// The rows of the Shape Data card, each with the editor of its type.
pub(super) fn ask_rows(ui: &mut Ui, t: &Tokens, d: &mut AskDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    egui::ScrollArea::vertical().id_salt("ask_data_rows").max_height(280.0).auto_shrink([false, true]).show(ui, |ui| {
        ui.set_width(ui.available_width());
        for row in d.rows.iter_mut() {
            heading(ui, t, &row.label);
            let key = format!("ask.{}", row.row);
            let choices: Vec<String> = match row.kind.as_str() {
                "boolean" => vec!["TRUE".to_owned(), "FALSE".to_owned()],
                "fixed_list" | "variable_list" => row.items.clone(),
                _ => Vec::new(),
            };
            if choices.is_empty() {
                let out = TextEdit::singleline(&mut row.value)
                    .font(theme::font(size::LABEL))
                    .text_color(t.text)
                    .desired_width(ui.available_width())
                    .char_limit(4_096)
                    .show(ui);
                out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &row.label));
                let rect = out.response.rect;
                if !row.prompt.is_empty() {
                    let response: &egui::Response = &out.response;
                    response.clone().screen_tip(&row.prompt);
                }
                seen.push((key, rect, true));
            } else {
                let combo = egui::ComboBox::from_id_salt(("ask_data_combo", &row.row))
                    .selected_text(RichText::new(if row.value.is_empty() { " " } else { row.value.as_str() }).font(theme::font(size::LABEL)))
                    .width(ui.available_width() - 8.0);
                let shown = combo.show_ui(ui, |ui| {
                    for (at, choice) in choices.iter().enumerate() {
                        let resp = ui.selectable_label(*choice == row.value, choice);
                        seen.push((format!("{key}.item.{at}"), resp.rect, true));
                        if resp.clicked() {
                            row.value.clone_from(choice);
                        }
                    }
                });
                shown.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &row.label));
                seen.push((key, shown.response.rect, true));
            }
            ui.add_space(4.0);
        }
    });
}

/// The refusal of OK, Help, OK and Cancel.
pub(super) fn ask_error_and_buttons(ui: &mut Ui, t: &Tokens, d: &AskDialog, pressed: &mut Pressed, seen: &mut Vec<(String, egui::Rect, bool)>) {
    if let Some(error) = &d.error {
        ui.add_space(4.0);
        let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("ask.error".to_owned(), said.rect, true));
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "ask_shape_data", None);
        for (label, key, is_ok) in [("OK", "ask.ok", true), ("Cancel", "ask.cancel", false)] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
                if is_ok { pressed.ok = true } else { pressed.cancel = true }
            }
        }
    });
}

/// Escape is Cancel and Enter is OK while no list is open and nothing is being typed in.
pub(super) fn ask_keys(ctx: &Context, typing: bool, list_open: bool, pressed: &mut Pressed) {
    if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        pressed.cancel = true;
    }
    if !typing && !list_open && crate::window::widgets::take_default_enter(ctx) {
        pressed.ok = true;
    }
}
