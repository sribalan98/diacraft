//! The phases of the Field dialog: its sections, keys, seen notes and finish.

use diacraft_engine::draw::data_graphic::definition::MAX_FIELD_CHARS;
use egui::{Context, Key, Modifiers, RichText, TextEdit, Ui, vec2};

use super::{FieldDialog, Pressed};
use crate::app::DiacraftApp;
use crate::insert::links::{ROW_H, heading, list_row};
use crate::window::theme::{self, Tokens, size};

impl DiacraftApp {
    /// The checks before the dialog is drawn: an item dialog that went closes this one, and a stale sample is asked again.
    pub(super) fn field_prepare(&mut self) {
        // The item's dialog may have gone without this one (another drawing replaced the one it was about).
        if self.ui.data_graphic_item.is_none() {
            self.close_item_field();
        }
        if self.ui.insert.field.as_ref().is_some_and(|d| d.stale) {
            self.refresh_field_sample();
        }
    }

    /// Notes the elements the dialog showed, for the tests and `ui.inspect`.
    pub(super) fn field_note_seen(&mut self, seen: Vec<(String, egui::Rect, bool)>) {
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
    }

    /// Applies what the dialog changed and pressed: Cancel closes it, OK sends the field.
    pub(super) fn field_finish(&mut self, mut dialog: FieldDialog, pressed: Pressed, changed: bool) {
        if changed {
            // Only a field of a shape's text has a sample to ask for again.
            dialog.stale = !dialog.for_item();
            dialog.error = None;
        }
        self.ui.insert.field = Some(dialog);
        if pressed.cancel {
            self.close_field();
        } else if pressed.ok {
            self.apply_field();
        }
    }
}

/// The two lists, Category and Field name, side by side. → whether a choice changed the dialog.
pub(super) fn field_lists(ui: &mut Ui, t: &Tokens, width: f32, dialog: &mut FieldDialog, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    let mut changed = false;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let column = (width - 12.0) / 2.0;
        ui.vertical(|ui| {
            ui.set_width(column);
            heading(ui, t, "Category");
            egui::ScrollArea::vertical().id_salt("field_categories").max_height(ROW_H * 8.0 + 8.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for at in 0..dialog.categories.len() {
                    let (label, key) = (dialog.categories[at].label.clone(), format!("field.category.{}", dialog.categories[at].id));
                    let chosen = dialog.cat == Some(at);
                    if list_row(ui, t, &label, chosen, key, seen) && !chosen {
                        dialog.cat = Some(at);
                        dialog.field = 0;
                        dialog.format = 0;
                        changed = true;
                    }
                }
            });
        });
        ui.vertical(|ui| {
            ui.set_width(column);
            heading(ui, t, "Field name");
            let listed = dialog.category().map(|c| c.fields.clone()).unwrap_or_default();
            egui::ScrollArea::vertical().id_salt("field_names").max_height(ROW_H * 8.0 + 8.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                if dialog.is_custom() {
                    ui.label(RichText::new("Type a ShapeSheet formula below.").font(theme::font(size::LABEL)).color(t.text_disabled));
                } else if listed.is_empty()
                    && let Some(category) = dialog.category().filter(|c| !c.none.is_empty())
                {
                    ui.label(RichText::new(category.none).font(theme::font(size::LABEL)).color(t.text_disabled));
                }
                for (at, f) in listed.iter().enumerate() {
                    if list_row(ui, t, &f.label, at == dialog.field, format!("field.field.{}", f.id), seen) && at != dialog.field {
                        dialog.field = at;
                        dialog.format = 0;
                        changed = true;
                    }
                }
            });
        });
    });
    changed
}

/// The Custom formula box: shown for a custom formula and always for a data graphic item. → whether the text changed.
pub(super) fn field_custom_formula(ui: &mut Ui, t: &Tokens, dialog: &mut FieldDialog, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    ui.add_space(8.0);
    // Insert > Field shows the box with Custom Formula; More Fields... always does, greyed for the other categories.
    let custom = dialog.is_custom();
    let for_item = dialog.for_item();
    let mut changed = false;
    if custom || for_item {
        heading(ui, t, "Custom formula");
        let out = ui
            .add_enabled_ui(custom, |ui| {
                TextEdit::singleline(&mut dialog.formula)
                    .font(theme::font(size::LABEL))
                    .text_color(if custom { t.text } else { t.text_disabled })
                    .desired_width(ui.available_width())
                    .char_limit(if for_item { MAX_FIELD_CHARS } else { 4_096 })
                    .show(ui)
            })
            .inner;
        out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, custom, "Custom formula"));
        seen.push(("field.formula".to_owned(), out.response.rect, custom));
        changed = out.response.changed();
        ui.add_space(6.0);
    }
    changed
}

/// The Data Format list and the Sample data format row of a shape's text field. → whether the format changed.
pub(super) fn field_formats(ui: &mut Ui, t: &Tokens, dialog: &mut FieldDialog, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    let mut changed = false;
    if !dialog.for_item() {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Data Format").font(theme::font(size::LABEL)).color(t.text_dim));
            let formats = dialog.formats().to_vec();
            let shown =
                if dialog.format == 0 { "Default".to_owned() } else { formats.get(dialog.format - 1).map_or_else(String::new, |f| f.label.clone()) };
            let combo = egui::ComboBox::from_id_salt("field_format").selected_text(RichText::new(shown).font(theme::font(size::LABEL))).width(200.0);
            let out = combo.show_ui(ui, |ui| {
                if ui.selectable_label(dialog.format == 0, "Default").clicked() {
                    dialog.format = 0;
                    changed = true;
                }
                for (at, f) in formats.iter().enumerate() {
                    if ui.selectable_label(dialog.format == at + 1, &f.label).clicked() {
                        dialog.format = at + 1;
                        changed = true;
                    }
                }
            });
            out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Data Format"));
            seen.push(("field.format".to_owned(), out.response.rect, true));
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Sample data format").font(theme::font(size::LABEL)).color(t.text_dim));
            match &dialog.sample {
                Ok(text) if text.is_empty() => ui.label(RichText::new("(nothing)").font(theme::font(size::LABEL)).color(t.text_disabled)),
                Ok(text) => ui.label(RichText::new(text.as_str()).font(theme::font(size::LABEL)).color(t.text)),
                Err(why) => ui.label(RichText::new(why.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)),
            };
        });
    }
    changed
}

/// The error line and the OK and Cancel buttons.
pub(super) fn field_error_and_buttons(
    ui: &mut Ui,
    t: &Tokens,
    dialog: &FieldDialog,
    seen: &mut Vec<(String, egui::Rect, bool)>,
    pressed: &mut Pressed,
) {
    if let Some(error) = &dialog.error {
        ui.add_space(4.0);
        ui.label(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text));
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        // The two uses of the dialog have help of their own.
        if dialog.for_item() {
            crate::window::widgets::dialog_help(ui, "data_graphic_field", None);
        } else {
            crate::window::widgets::dialog_help(ui, "field", None);
        }
        for (label, key, is_ok) in [("OK", "field.ok", true), ("Cancel", "field.cancel", false)] {
            let enabled = !is_ok || dialog.can_ok();
            let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, enabled));
            if b.clicked() {
                if is_ok { pressed.ok = true } else { pressed.cancel = true }
            }
        }
    });
}

/// Enter is OK before the dialog is drawn, while no box has the keyboard and no list is open.
pub(super) fn field_enter_key(ctx: &Context, list_open: bool, dialog: &FieldDialog, pressed: &mut Pressed) {
    if !list_open && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
        pressed.ok = dialog.can_ok();
    }
}

/// Escape is Cancel after the dialog is drawn, while no list is open.
pub(super) fn field_escape_key(ctx: &Context, list_open: bool, pressed: &mut Pressed) {
    if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        pressed.cancel = true;
    }
}
