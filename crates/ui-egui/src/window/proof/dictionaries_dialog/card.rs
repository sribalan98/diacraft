//! The card of the Custom Dictionaries window: the list with its buttons and the language of the dictionary marked, or the words of one list.

use diacraft_i18n::tl;
use egui::{Context, Id, Key, Modifiers, Rect, RichText, Ui, vec2};

use super::{Action, DictionariesDialog, Entry};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};

const ROW_H: f32 = 22.0;
type Seen = Vec<(String, Rect, bool)>;

pub(super) fn show(app: &mut DiacraftApp, ctx: &Context, t: Tokens, dialog: &mut DictionariesDialog) -> Option<Action> {
    let screen = ctx.content_rect();
    let width = (screen.width() - 60.0).clamp(280.0, 440.0);
    let height = (screen.height() - 330.0).clamp(ROW_H * 3.0, ROW_H * 8.0);
    let picker = app.has_dictionary_picker();
    let mut action = None;
    let mut seen: Seen = Vec::new();
    let modal = egui::Modal::new(Id::unique("custom_dictionaries")).backdrop_color(t.scrim).frame(DiacraftApp::card_frame(&t)).show(ctx, |ui| {
        ui.set_width(width);
        egui::ScrollArea::vertical()
            .id_salt("custom_dictionaries_card")
            .max_height((screen.height() - 60.0).max(160.0))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.set_width(width);
                if dialog.editing.is_some() {
                    words_view(ui, &t, dialog, height, &mut seen, &mut action);
                } else {
                    lists_view(ui, &t, dialog, height, picker, &mut seen, &mut action);
                }
                if let Some(error) = &dialog.error {
                    let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                    seen.push(("dictionaries.error".to_owned(), said.rect, true));
                }
            });
    });
    crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
    for (name, rect, enabled) in seen {
        app.note(name, rect, enabled);
    }
    if !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        action = Some(escape(dialog));
    }
    action
}

/// Escape leaves the word list, then the new name, then the window.
fn escape(dialog: &DictionariesDialog) -> Action {
    if dialog.editing.is_some() {
        Action::Back
    } else if dialog.new_name.is_some() {
        Action::CancelNew
    } else {
        Action::Close
    }
}

fn words(text: &str, t: &Tokens) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL)).color(t.text)
}

fn title(ui: &mut Ui, t: &Tokens, text: &str) {
    ui.label(RichText::new(text).font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(6.0);
}

fn button(ui: &mut Ui, name: &str, label: &str, enabled: bool, seen: &mut Seen) -> egui::Response {
    let response = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(72.0, 24.0)));
    seen.push((format!("dictionaries.{name}"), response.rect, enabled));
    response
}

/// The language of a dictionary, in words.
fn language_words(dialog: &DictionariesDialog, language: &str) -> String {
    if language == "all" {
        return tl!("All languages").to_owned();
    }
    dialog.languages.iter().find(|(tag, _)| tag == language).map_or_else(|| language.to_owned(), |(_, name)| name.clone())
}

fn row_words(dialog: &DictionariesDialog, entry: &Entry) -> String {
    let mut words = format!("{} \u{b7} {}", entry.name, language_words(dialog, &entry.language));
    if entry.default {
        words.push_str(" \u{b7} ");
        // i18n: In the row of a custom dictionary: it is the one that Add to Dictionary writes to.
        words.push_str(tl!("default"));
    }
    words.push_str(" \u{b7} ");
    words.push_str(&tl!("{n} words").replace("{n}", &entry.words.to_string()));
    words
}

/// The dictionaries, the buttons on the one marked and its language.
fn lists_view(ui: &mut Ui, t: &Tokens, dialog: &mut DictionariesDialog, height: f32, picker: bool, seen: &mut Seen, action: &mut Option<Action>) {
    title(ui, t, tl!("Custom Dictionaries"));
    let frame = egui::Frame::new().fill(t.input_fill).stroke(egui::Stroke::new(1.0, t.input_border)).inner_margin(egui::Margin::same(2));
    let mut picked = None;
    frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        egui::ScrollArea::vertical().id_salt("dictionary_rows").max_height(height).min_scrolled_height(height).auto_shrink([false, false]).show(
            ui,
            |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if dialog.list.is_empty() {
                    ui.label(words(tl!("No custom dictionaries. Add to Dictionary makes Custom."), t));
                }
                for (n, entry) in dialog.list.iter().enumerate() {
                    let row = egui::Button::selectable(n == dialog.selected, words(&row_words(dialog, entry), t));
                    let row = ui.add(row.min_size(vec2(ui.available_width(), ROW_H)));
                    seen.push((format!("dictionaries.row.{n}"), row.rect, true));
                    if row.clicked() {
                        picked = Some(n);
                    }
                }
            },
        );
    });
    if let Some(picked) = picked {
        dialog.selected = picked;
    }
    ui.add_space(6.0);
    let chosen = dialog.list.get(dialog.selected).cloned();
    ui.horizontal_wrapped(|ui| {
        // i18n: A button that makes a new custom dictionary.
        if button(ui, "new", tl!("New"), true, seen).clicked() {
            *action = Some(Action::New);
        }
        let attach = button(ui, "add", tl!("Add..."), picker, seen);
        if !picker {
            attach.disabled_screen_tip(tl!("Adding a file needs a file dialog, which this build does not have."));
        } else if attach.clicked() {
            *action = Some(Action::Attach);
        }
        if button(ui, "edit", tl!("Edit Word List"), chosen.is_some(), seen).clicked() {
            *action = Some(Action::EditWords);
        }
        if button(ui, "default", tl!("Change Default"), chosen.as_ref().is_some_and(|d| !d.default), seen).clicked() {
            *action = Some(Action::MakeDefault);
        }
        if button(ui, "remove", tl!("Remove"), chosen.is_some(), seen).clicked() {
            *action = Some(Action::Remove);
        }
    });
    if let Some(entry) = &chosen {
        language_box(ui, t, dialog, entry, seen, action);
    }
    if dialog.new_name.is_some() {
        new_name_row(ui, t, dialog, seen, action);
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "custom_dictionaries", None);
        if button(ui, "close", tl!("Close"), true, seen).clicked() {
            *action = Some(Action::Close);
        }
    });
}

fn language_box(ui: &mut Ui, t: &Tokens, dialog: &DictionariesDialog, entry: &Entry, seen: &mut Seen, action: &mut Option<Action>) {
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(words(tl!("Dictionary language"), t));
        let combo = egui::ComboBox::from_id_salt("dictionary_language")
            .selected_text(words(&language_words(dialog, &entry.language), t))
            .height(220.0)
            .show_ui(ui, |ui| {
                let all = std::iter::once(("all".to_owned(), tl!("All languages").to_owned())).chain(dialog.languages.iter().cloned());
                for (tag, name) in all {
                    if ui.selectable_label(tag == entry.language, words(&name, t)).clicked() && tag != entry.language {
                        *action = Some(Action::SetLanguage(tag));
                    }
                }
            });
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, tl!("Dictionary language")));
        seen.push(("dictionaries.language".to_owned(), combo.response.rect, true));
    });
}

/// The name of a new dictionary, with its Create and Cancel.
fn new_name_row(ui: &mut Ui, t: &Tokens, dialog: &mut DictionariesDialog, seen: &mut Seen, action: &mut Option<Action>) {
    let focus = dialog.focus;
    let Some(name) = dialog.new_name.as_mut() else { return };
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(words(tl!("Name"), t));
        let edit = ui.add(egui::TextEdit::singleline(name).desired_width(160.0).font(theme::font(size::LABEL)));
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Name")));
        seen.push(("dictionaries.name".to_owned(), edit.rect, true));
        if focus {
            edit.request_focus();
        }
        let named = !name.trim().is_empty();
        let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if button(ui, "create", tl!("Create"), named, seen).clicked() || (entered && named) {
            *action = Some(Action::Create);
        }
        if button(ui, "cancelNew", tl!("Cancel"), true, seen).clicked() {
            *action = Some(Action::CancelNew);
        }
    });
}

/// Edit Word List: the words, a box to add one, Delete and Delete All.
fn words_view(ui: &mut Ui, t: &Tokens, dialog: &mut DictionariesDialog, height: f32, seen: &mut Seen, action: &mut Option<Action>) {
    let focus = dialog.focus;
    let Some(list) = dialog.editing.as_mut() else { return };
    title(ui, t, &tl!("Edit Word List: {name}").replace("{name}", &list.name));
    ui.horizontal(|ui| {
        let edit = ui.add(egui::TextEdit::singleline(&mut list.add).desired_width(ui.available_width() - 90.0).font(theme::font(size::LABEL)));
        // i18n: The name of the box in which a word is typed, to add it to a custom dictionary.
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Word")));
        seen.push(("dictionaries.word".to_owned(), edit.rect, true));
        if focus {
            edit.request_focus();
        }
        let named = !list.add.trim().is_empty();
        let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if button(ui, "addWord", tl!("Add"), named, seen).clicked() || (entered && named) {
            *action = Some(Action::AddWord);
        }
    });
    word_rows(ui, t, list, height, seen);
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        if button(ui, "deleteWord", tl!("Delete"), list.selected.is_some(), seen).clicked() {
            *action = Some(Action::DeleteWord);
        }
        // Delete All cannot be undone: the first press arms it.
        let armed = list.confirm;
        let label = if armed { tl!("Delete All: press again") } else { tl!("Delete All") };
        if button(ui, "clear", label, !list.words.is_empty(), seen).clicked() {
            if armed { *action = Some(Action::ClearWords) } else { list.confirm = true }
        }
        // i18n: A button that closes the list of words and goes back to the list of dictionaries.
        if button(ui, "back", tl!("Done"), true, seen).clicked() {
            *action = Some(Action::Back);
        }
    });
}

fn word_rows(ui: &mut Ui, t: &Tokens, list: &mut super::WordList, height: f32, seen: &mut Seen) {
    let frame = egui::Frame::new().fill(t.input_fill).stroke(egui::Stroke::new(1.0, t.input_border)).inner_margin(egui::Margin::same(2));
    let mut picked = None;
    frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 0.0;
        let area = egui::ScrollArea::vertical().id_salt("word_rows").max_height(height).min_scrolled_height(height).auto_shrink([false, false]);
        area.show_rows(ui, ROW_H, list.words.len(), |ui, range| {
            for n in range {
                let Some(word) = list.words.get(n) else { continue };
                let row = egui::Button::selectable(list.selected == Some(n), words(word, t));
                let row = ui.add(row.min_size(vec2(ui.available_width(), ROW_H)));
                seen.push((format!("dictionaries.item.{n}"), row.rect, true));
                if row.clicked() {
                    picked = Some(n);
                }
            }
        });
    });
    if picked.is_some() {
        list.selected = picked;
        list.confirm = false;
    }
}
