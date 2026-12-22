//! The card of the Spelling window: the word in its line, Change to, the suggestions, the buttons at the right, and Options and Cancel along the bottom.

use diacraft_i18n::tl;
use egui::{Area, Context, Id, Key, Modifiers, Rect, RichText, Ui, vec2};

use super::{Act, SpellingDialog, Stage, answer};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The width of the column of buttons, in points.
const BUTTONS_W: f32 = 120.0;
/// The height of a row of the suggestions, in points.
const ROW_H: f32 = 22.0;

/// What a press on the card chose.
pub(super) enum Pressed {
    Act(Act),
    Options,
    /// OK on the card that says the check is complete.
    Close,
}

/// The names the card's parts are noted under, with their rectangles.
type Seen = Vec<(String, Rect, bool)>;

/// Draws the card at its side, over the drawing, with no shade on it (the backdrop is the theme's transparent fill, which still takes the pointer from the drawing): the word stays readable. `covered`: another window stands over it, so it takes no press.
pub(super) fn show(app: &mut DiacraftApp, ctx: &Context, t: Tokens, dialog: &mut SpellingDialog, covered: bool) -> Option<Pressed> {
    let screen = ctx.content_rect();
    let width = (screen.width() - 2.0 * super::GAP - 24.0).clamp(280.0, 420.0);
    let id = Id::unique("spelling_dialog");
    let (anchor, offset) = dialog.side.anchor();
    let area: Area = egui::Modal::default_area(id).anchor(anchor, offset);
    let line = dialog.stop().and_then(|stop| {
        let doc = app.session.document()?;
        let view = diacraft_engine::draw::shown_text_view(doc, stop.page, stop.id)?;
        Some(answer::line_around(&view.chars, stop.start, stop.end))
    });
    let max_h = (screen.height() - 2.0 * super::GAP - 40.0).max(160.0);
    let mut pressed = None;
    let mut seen: Seen = Vec::new();
    let modal = egui::Modal::new(id).area(area).backdrop_color(t.control_idle_fill).frame(DiacraftApp::card_frame(&t)).show(ctx, |ui| {
        ui.set_width(width);
        if covered {
            ui.disable();
        }
        egui::ScrollArea::vertical().id_salt("spelling_card").max_height(max_h).auto_shrink([false, true]).show(ui, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(tl!("Spelling")).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            body(ui, &t, dialog, line.as_ref(), &mut seen, &mut pressed);
        });
    });
    for (name, rect, enabled) in seen {
        app.note(name, rect, enabled);
    }
    app.note("spelling.card", modal.response.rect, true);
    dialog.size = modal.response.rect.size();
    if !covered {
        keys(ctx, dialog, &mut pressed);
    }
    pressed
}

/// Escape is Cancel, or OK on the last card; Enter is the card's default when no control has the keyboard.
fn keys(ctx: &Context, dialog: &SpellingDialog, pressed: &mut Option<Pressed>) {
    let done = matches!(dialog.stage, Stage::Done { .. });
    if !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        *pressed = Some(if done { Pressed::Close } else { Pressed::Act(Act::Cancel) });
    }
    if done && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
        *pressed = Some(Pressed::Close);
    }
}

fn words(text: &str, t: &Tokens) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL)).color(t.text)
}

fn dim(text: &str, t: &Tokens) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL)).color(t.text_dim)
}

fn button(ui: &mut Ui, name: &str, label: &str, enabled: bool, min: f32, seen: &mut Seen) -> bool {
    let button = egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(min, 26.0));
    let response = ui.add_enabled(enabled, button);
    seen.push((format!("spelling.{name}"), response.rect, enabled));
    response.clicked()
}

fn body(ui: &mut Ui, t: &Tokens, dialog: &mut SpellingDialog, line: Option<&(String, String)>, seen: &mut Seen, pressed: &mut Option<Pressed>) {
    match &dialog.stage {
        Stage::Searching { page, pages } => {
            let at = page.saturating_add(1).to_string();
            let says = if *pages == 0 {
                tl!("Checking...").to_owned()
            } else {
                tl!("Checking page {page} of {pages}...").replace("{page}", &at).replace("{pages}", &pages.to_string())
            };
            let said = ui.label(words(&says, t));
            seen.push(("spelling.progress".to_owned(), said.rect, true));
        }
        Stage::Found(_) => found(ui, t, dialog, line, seen, pressed),
        Stage::Done { unchecked, cut } => done(ui, t, unchecked, *cut, dialog.said.as_deref(), dialog.error.as_deref(), seen),
    }
    ui.add_space(8.0);
    bottom(ui, dialog, seen, pressed);
}

/// The word at its stop: the line, Change to, the suggestions and the buttons at the right.
fn found(ui: &mut Ui, t: &Tokens, dialog: &mut SpellingDialog, line: Option<&(String, String)>, seen: &mut Seen, pressed: &mut Option<Pressed>) {
    let Some(stop) = dialog.stop().cloned() else { return };
    let beside = ui.available_width() - BUTTONS_W - 8.0;
    let caption = if stop.repeated { tl!("Repeated word") } else { tl!("Not in dictionary") };
    ui.label(dim(caption, t));
    context_line(ui, t, &stop.word, line, seen);
    ui.add_space(6.0);
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(beside.max(140.0));
            ui.label(dim(tl!("Change to"), t));
            change_box(ui, dialog, &stop, seen, pressed);
            ui.add_space(6.0);
            ui.label(dim(tl!("Suggestions"), t));
            suggestions(ui, t, dialog, &stop, seen, pressed);
        });
        ui.vertical(|ui| buttons(ui, dialog, seen, pressed));
    });
    if dialog.dictionaries.len() > 1 {
        add_words_to(ui, t, dialog, seen);
    }
    for (words_said, name) in [(dialog.said.as_deref(), "spelling.said"), (dialog.error.as_deref(), "spelling.error")] {
        if let Some(said) = words_said {
            let said = ui.add(egui::Label::new(RichText::new(said).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            seen.push((name.to_owned(), said.rect, true));
        }
    }
}

/// The line the word stands in, the word marked.
fn context_line(ui: &mut Ui, t: &Tokens, word: &str, line: Option<&(String, String)>, seen: &mut Seen) {
    let (before, after) = line.cloned().unwrap_or_default();
    let font = theme::font(size::LABEL);
    let plain = egui::TextFormat { font_id: font.clone(), color: t.text_dim, ..Default::default() };
    let marked = egui::TextFormat { font_id: font, color: t.text, underline: egui::Stroke::new(1.5, t.proof_mark), ..Default::default() };
    let mut job = egui::text::LayoutJob::default();
    job.append(&before, 0.0, plain.clone());
    job.append(word, 0.0, marked);
    job.append(&after, 0.0, plain);
    job.wrap.max_width = ui.available_width() - 16.0;
    let frame = egui::Frame::new()
        .fill(t.input_fill)
        .stroke(egui::Stroke::new(1.0, t.input_border))
        .inner_margin(egui::Margin::same(6))
        .corner_radius(egui::CornerRadius::same(3));
    let shown = frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        let label = ui.add(egui::Label::new(job).wrap());
        label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{before}{word}{after}")));
    });
    seen.push(("spelling.context".to_owned(), shown.response.rect, true));
}

/// Change to: the suggestion picked, edited as the person likes; its Enter is Change.
fn change_box(ui: &mut Ui, dialog: &mut SpellingDialog, stop: &answer::Stop, seen: &mut Seen, pressed: &mut Option<Pressed>) {
    let editable = !stop.repeated && !stop.locked;
    let edit = egui::TextEdit::singleline(&mut dialog.change_to).desired_width(ui.available_width()).font(theme::font(size::LABEL));
    let edit = ui.add_enabled(editable, edit);
    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, editable, tl!("Change to")));
    seen.push(("spelling.changeTo".to_owned(), edit.rect, editable));
    if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && dialog.allows(Act::Change).is_ok() {
        *pressed = Some(Pressed::Act(Act::Change));
    }
}

/// The dictionaries' words for it; a click puts one in Change to, a double click changes the word.
fn suggestions(ui: &mut Ui, t: &Tokens, dialog: &mut SpellingDialog, stop: &answer::Stop, seen: &mut Seen, pressed: &mut Option<Pressed>) {
    let height = (ui.ctx().content_rect().height() - 330.0).clamp(ROW_H * 3.0, ROW_H * 6.0);
    let frame = egui::Frame::new().fill(t.input_fill).stroke(egui::Stroke::new(1.0, t.input_border)).inner_margin(egui::Margin::same(2));
    let mut picked = None;
    let shown = frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        egui::ScrollArea::vertical().id_salt("spelling_suggestions").max_height(height).min_scrolled_height(height).auto_shrink([false, false]).show(
            ui,
            |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if stop.suggestions.is_empty() && !stop.repeated {
                    ui.label(dim(tl!("No suggestions"), t));
                }
                for (n, suggestion) in stop.suggestions.iter().enumerate() {
                    let row = egui::Button::selectable(*suggestion == dialog.change_to, words(suggestion, t));
                    let row = ui.add_enabled(!stop.locked, row.min_size(vec2(ui.available_width(), ROW_H)));
                    seen.push((format!("spelling.suggestion.{n}"), row.rect, !stop.locked));
                    if row.clicked() {
                        picked = Some(suggestion.clone());
                    }
                    if row.double_clicked() {
                        *pressed = Some(Pressed::Act(Act::Change));
                    }
                }
            },
        );
    });
    seen.push(("spelling.suggestions".to_owned(), shown.response.rect, true));
    if let Some(picked) = picked {
        dialog.change_to = picked;
    }
}

/// Ignore, Ignore All, Add; Change, Change All; Delete, Delete All: each enabled when the word allows it.
fn buttons(ui: &mut Ui, dialog: &SpellingDialog, seen: &mut Seen, pressed: &mut Option<Pressed>) {
    ui.spacing_mut().item_spacing.y = 4.0;
    let groups: [&[(Act, &str, &str)]; 3] = [
        &[(Act::Ignore, "ignore", tl!("Ignore")), (Act::IgnoreAll, "ignoreAll", tl!("Ignore All")), (Act::Add, "add", tl!("Add"))],
        // i18n: Buttons of the Spelling window: put the word of Change to in place of the word found, here or everywhere.
        &[(Act::Change, "change", tl!("Change")), (Act::ChangeAll, "changeAll", tl!("Change All"))],
        &[(Act::Delete, "delete", tl!("Delete")), (Act::DeleteAll, "deleteAll", tl!("Delete All"))],
    ];
    for (n, group) in groups.into_iter().enumerate() {
        if n > 0 {
            ui.add_space(8.0);
        }
        for (act, name, label) in group {
            if button(ui, name, label, dialog.allows(*act).is_ok(), BUTTONS_W, seen) {
                *pressed = Some(Pressed::Act(*act));
            }
        }
    }
}

/// The dictionary Add writes to, shown with more than one.
fn add_words_to(ui: &mut Ui, t: &Tokens, dialog: &mut SpellingDialog, seen: &mut Seen) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(dim(tl!("Add words to"), t));
        let shown = dialog.dictionaries.get(dialog.add_to).cloned().unwrap_or_default();
        let combo = egui::ComboBox::from_id_salt("spelling_add_to").selected_text(words(&shown, t)).show_ui(ui, |ui| {
            for (n, name) in dialog.dictionaries.iter().enumerate() {
                ui.selectable_value(&mut dialog.add_to, n, words(name, t));
            }
        });
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, tl!("Add words to")));
        seen.push(("spelling.addTo".to_owned(), combo.response.rect, true));
    });
}

/// The end of the check: the message, and what was not checked.
fn done(ui: &mut Ui, t: &Tokens, unchecked: &[(String, String)], cut: bool, said: Option<&str>, error: Option<&str>, seen: &mut Seen) {
    if let Some(error) = error {
        let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("spelling.error".to_owned(), said.rect, true));
    } else {
        let message = ui.label(words(tl!("The spelling check is complete."), t));
        seen.push(("spelling.complete".to_owned(), message.rect, true));
    }
    if !unchecked.is_empty() {
        ui.add_space(4.0);
        ui.label(dim(tl!("Not checked:"), t));
        for (n, (name, why)) in unchecked.iter().enumerate() {
            let line = ui.add(egui::Label::new(words(&format!("{name}: {why}"), t)).wrap());
            seen.push((format!("spelling.unchecked.{n}"), line.rect, true));
        }
    }
    if cut {
        ui.add(egui::Label::new(dim(tl!("A text longer than a million characters was checked up to its first million."), t)).wrap());
    }
    if let Some(said) = said {
        let said = ui.add(egui::Label::new(RichText::new(said).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("spelling.said".to_owned(), said.rect, true));
    }
}

/// Help, then Options and Cancel, or OK at the end.
fn bottom(ui: &mut Ui, dialog: &SpellingDialog, seen: &mut Seen, pressed: &mut Option<Pressed>) {
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "spelling", None);
        if matches!(dialog.stage, Stage::Done { .. }) {
            if button(ui, "ok", tl!("OK"), true, 84.0, seen) {
                *pressed = Some(Pressed::Close);
            }
        } else {
            // i18n: A button of the Spelling window: it opens the Options dialog.
            if button(ui, "options", tl!("Options"), true, 84.0, seen) {
                *pressed = Some(Pressed::Options);
            }
            if button(ui, "cancel", tl!("Cancel"), true, 84.0, seen) {
                *pressed = Some(Pressed::Act(Act::Cancel));
            }
        }
    });
}
