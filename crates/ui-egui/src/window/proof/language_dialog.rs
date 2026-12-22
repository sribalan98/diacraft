//! The Language window (Review, Language, Set Proofing Language, and a click on the status bar's language): the language of the text selected, of the shapes
//! selected or of the drawing.
//!
//! **What it lists** is `language.list`: the person's editing languages first, a line, then every language by name, each with its proofing state when the engine says
//! one. With text or shapes selected a box, Do not check spelling, follows. OK writes only what was changed: `text.format` through `format.text` for text and shapes,
//! `document.language` with nothing selected, one undo step either way.

use egui::{Context, Id, Key, Modifiers, Rect, RichText, Sense, Ui, vec2};
use serde_json::{Map, Value, json};

use diacraft_engine::undo_label;

use super::states::state_words;
use crate::app::DiacraftApp;
use crate::features::format::{OnView, SELECTION_ELSEWHERE};
use crate::window::theme::{self, Tokens, size};

/// The most entries the window keeps: the engine lists its table, the person's languages and the drawing's.
const MOST_ENTRIES: usize = 2_000;

/// The height of a row of the list, in points.
const ROW_H: f32 = 22.0;

/// What the window sets: its OK writes to this.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Scope {
    Drawing,
    /// The characters selected in the open text box of one shape, all of its text for a caret.
    Text {
        page: u32,
        id: u32,
        range: Option<(usize, usize)>,
    },
    Shapes {
        page: u32,
        ids: Vec<u32>,
    },
}

/// One language of the list.
#[derive(Clone, Debug)]
struct Entry {
    tag: String,
    name: String,
    editing: bool,
    state: Option<&'static str>,
}

/// The window while it is open.
pub(crate) struct LanguageDialog {
    scope: Scope,
    entries: Vec<Entry>,
    filter: String,
    /// The language marked, and the one the selection had when the window opened (`None`: mixed, or no language).
    chosen: Option<String>,
    start: Option<String>,
    /// What "Do not check spelling" shows, `None` for a mixed selection, and what it showed when the window opened.
    skip: Option<bool>,
    skip_start: Option<bool>,
    /// The first frame scrolls the list to the language marked and gives the filter the keyboard.
    opening: bool,
    error: Option<String>,
}

/// The names the window's parts are noted under, with their rectangles.
type Seen = Vec<(String, Rect, bool)>;

impl DiacraftApp {
    /// Whether the Language window is open, and on what: `drawing`, `text` or `shapes`. For tests and agents.
    pub fn language_dialog_scope(&self) -> Option<&'static str> {
        self.ui.proof.language_dialog.as_ref().map(|d| match d.scope {
            Scope::Drawing => "drawing",
            Scope::Text { .. } => "text",
            Scope::Shapes { .. } => "shapes",
        })
    }

    /// Opens the window on the characters selected in the open text box, else on the shapes selected, else on the drawing; one that is open stays. `Err` says why
    /// it cannot open.
    pub(crate) fn open_language_dialog(&mut self) -> Result<(), String> {
        if self.ui.proof.language_dialog.is_some() {
            return Ok(());
        }
        let scope = self.language_scope()?;
        let at = self.language_at(&scope);
        let (start, skip) = marked(&at);
        let listed = self.session.execute("language.list", &json!({})).map_err(|e| e.to_string())?;
        self.ui.proof.language_dialog = Some(LanguageDialog {
            entries: entries(&listed),
            scope,
            filter: String::new(),
            chosen: start.clone(),
            start,
            skip,
            skip_start: skip,
            opening: true,
            error: None,
        });
        Ok(())
    }

    fn language_scope(&mut self) -> Result<Scope, String> {
        if let Some(open) = self.open_text_selection() {
            return Ok(Scope::Text { page: open.page, id: open.id, range: open.range });
        }
        match self.selection_on_view() {
            OnView::NoDocument => Err("no document open".to_owned()),
            OnView::Nothing => Ok(Scope::Drawing),
            OnView::Elsewhere => Err(SELECTION_ELSEWHERE.to_owned()),
            OnView::Here(page, ids) => Ok(Scope::Shapes { page, ids }),
        }
    }

    /// The `language.at` of what the window sets. Characters typed and not yet sent put the range past the shape's text: the whole shape is read then.
    fn language_at(&mut self, scope: &Scope) -> Value {
        let params = match scope {
            Scope::Drawing => json!({}),
            Scope::Shapes { page, ids } => json!({"page": page, "ids": ids}),
            Scope::Text { page, id, range: Some((start, end)) } => json!({"page": page, "ids": [id], "start": start, "end": end}),
            Scope::Text { page, id, range: None } => json!({"page": page, "ids": [id]}),
        };
        if let Ok(at) = self.session.execute("language.at", &params) {
            return at;
        }
        if let Scope::Text { page, id, .. } = scope
            && let Ok(at) = self.session.execute("language.at", &json!({"page": page, "ids": [id]}))
        {
            return at;
        }
        Value::Null
    }

    pub(crate) fn close_language_dialog(&mut self) {
        self.ui.proof.language_dialog = None;
    }

    /// OK: one command for what was changed, and the window closes. A refusal is said in the window, which stays open.
    fn apply_language_dialog(&mut self) {
        let Some(dialog) = self.ui.proof.language_dialog.as_ref() else { return };
        let language = dialog.chosen.clone().filter(|tag| Some(tag) != dialog.start.as_ref());
        let skip = dialog.skip.filter(|_| dialog.skip != dialog.skip_start);
        let result = match dialog.scope {
            Scope::Drawing => match language {
                Some(tag) => self.execute("document.language", &json!({"language": tag})).map(|_| ()),
                None => Ok(()),
            },
            Scope::Text { .. } | Scope::Shapes { .. } => self.apply_to_text(language, skip),
        };
        match result {
            Ok(()) => self.close_language_dialog(),
            Err(e) => {
                if let Some(d) = self.ui.proof.language_dialog.as_mut() {
                    d.error = Some(e.to_string());
                }
            }
        }
    }

    /// The language and Do not check spelling of the characters or shapes selected, as one undo step; nothing changed sends nothing.
    fn apply_to_text(&mut self, language: Option<String>, skip: Option<bool>) -> diacraft_engine::Result<()> {
        let mut params = Map::new();
        if let Some(tag) = language {
            params.insert("language".to_owned(), Value::String(tag));
        }
        if let Some(on) = skip {
            params.insert("no_proofing".to_owned(), Value::Bool(on));
        }
        if params.is_empty() {
            return Ok(());
        }
        params.insert("label".to_owned(), json!(undo_label::SET_LANGUAGE));
        self.execute("format.text", &Value::Object(params)).map(|_| ())
    }

    pub(crate) fn language_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.proof.language_dialog.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(260.0, 420.0);
        let list_h = (screen.height() - 260.0).clamp(88.0, 264.0);
        // Enter is OK while no control has the keyboard; the filter's Enter marks the first language it keeps.
        let typing = ctx.text_edit_focused();
        let mut seen: Seen = Vec::new();
        let (mut ok, mut cancel) = (false, false);
        let modal = egui::Modal::new(Id::unique("language_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            body(ui, &t, &mut dialog, list_h, &mut seen, &mut ok);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "language", None);
                for (label, key) in [("OK", "language.ok"), ("Cancel", "language.cancel")] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if key == "language.ok" { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        ok |= !typing && crate::window::widgets::take_default_enter(ctx);
        cancel |= ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        dialog.opening = false;
        self.ui.proof.language_dialog = Some(dialog);
        if cancel {
            self.close_language_dialog();
        } else if ok {
            self.apply_language_dialog();
        }
    }
}

/// The entries of a `language.list` answer.
fn entries(answer: &Value) -> Vec<Entry> {
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    let listed = answer.get("languages").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    listed
        .iter()
        .take(MOST_ENTRIES)
        .filter_map(|v| {
            Some(Entry {
                tag: text(v, "tag")?,
                name: text(v, "name")?,
                editing: v.get("editing").and_then(Value::as_bool) == Some(true),
                state: state_words(v),
            })
        })
        .collect()
}

/// The language and the Do not check spelling of a `language.at` answer: `None` for a mixed one, and for no language.
fn marked(at: &Value) -> (Option<String>, Option<bool>) {
    let language = at.get("language").and_then(Value::as_str).filter(|l| !matches!(*l, "mixed" | "x-none")).map(str::to_owned);
    (language, at.get("no_proofing").and_then(Value::as_bool))
}

/// The entries the filter keeps: the ones whose name or tag holds its words, in any case. All of them for no words.
fn kept<'a>(entries: &'a [Entry], filter: &str) -> Vec<&'a Entry> {
    let words = filter.trim().to_lowercase();
    entries.iter().filter(|e| words.is_empty() || e.name.to_lowercase().contains(&words) || e.tag.to_lowercase().contains(&words)).collect()
}

/// Where the line between the editing languages and the rest stands among the rows: after the editing ones, when both kinds are shown and no filter narrows the list.
fn line_at(shown: &[&Entry], filtered: bool) -> Option<usize> {
    let editing = shown.iter().take_while(|e| e.editing).count();
    (!filtered && editing > 0 && editing < shown.len()).then_some(editing)
}

/// The window's title, caption, filter, list, box and refusal.
fn body(ui: &mut Ui, t: &Tokens, d: &mut LanguageDialog, list_h: f32, seen: &mut Seen, ok: &mut bool) {
    let drawing = d.scope == Scope::Drawing;
    let title = if drawing { "Language of the drawing" } else { "Language" };
    let caption = if drawing { "Set the drawing's language to" } else { "Mark selected text as" };
    ui.label(RichText::new(title).font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(6.0);
    ui.label(RichText::new(caption).font(theme::font(size::LABEL)).color(t.text_dim));
    filter_box(ui, d, seen, ok);
    ui.add_space(4.0);
    language_rows(ui, t, d, list_h, seen, ok);
    if !drawing {
        ui.add_space(6.0);
        skip_box(ui, d, seen);
    }
    if let Some(error) = &d.error {
        ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
    }
}

/// The box that narrows the list. Its Enter marks the first language its words keep, and with no words in it is OK.
fn filter_box(ui: &mut Ui, d: &mut LanguageDialog, seen: &mut Seen, ok: &mut bool) {
    let edit = ui.add(
        egui::TextEdit::singleline(&mut d.filter).desired_width(ui.available_width()).hint_text("Find a language").font(theme::font(size::LABEL)),
    );
    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Find a language"));
    seen.push(("language.filter".to_owned(), edit.rect, true));
    if d.opening {
        edit.request_focus();
    }
    if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
        if d.filter.trim().is_empty() {
            *ok = true;
        } else if let Some(first) = kept(&d.entries, &d.filter).first() {
            d.chosen = Some(first.tag.clone());
        }
    }
}

/// The list: a row for each language the filter keeps, and the line after the editing ones. A double-click takes a language.
fn language_rows(ui: &mut Ui, t: &Tokens, d: &mut LanguageDialog, height: f32, seen: &mut Seen, ok: &mut bool) {
    let shown = kept(&d.entries, &d.filter);
    let line = line_at(&shown, !d.filter.trim().is_empty());
    let rows = shown.len() + usize::from(line.is_some());
    let mut area = egui::ScrollArea::vertical().id_salt("language_list").min_scrolled_height(height).max_height(height).auto_shrink([false, false]);
    if d.opening
        && let Some(at) = shown.iter().position(|e| d.chosen.as_deref() == Some(e.tag.as_str()))
    {
        let row = at + usize::from(line.is_some_and(|l| at >= l));
        area = area.vertical_scroll_offset((row.saturating_sub(2)) as f32 * ROW_H);
    }
    let chosen = d.chosen.clone();
    let mut picked = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
        let out = area.show_rows(ui, ROW_H, rows, |ui, range| {
            for row in range {
                if line == Some(row) {
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
                    ui.painter().hline(rect.x_range(), rect.center().y, egui::Stroke::new(1.0, t.separator));
                    continue;
                }
                let at = row - usize::from(line.is_some_and(|l| row > l));
                let Some(entry) = shown.get(at) else { continue };
                if language_row(ui, t, entry, chosen.as_deref() == Some(entry.tag.as_str()), seen, ok) {
                    picked = Some(entry.tag.clone());
                }
            }
        });
        seen.push(("language.list".to_owned(), out.inner_rect, true));
    });
    if picked.is_some() {
        d.chosen = picked;
    }
}

/// One language of the list; a double-click takes it. → whether it was pressed.
fn language_row(ui: &mut Ui, t: &Tokens, entry: &Entry, on: bool, seen: &mut Seen, ok: &mut bool) -> bool {
    let words = entry.state.map_or_else(|| entry.name.clone(), |state| format!("{} \u{b7} {state}", entry.name));
    let button = egui::Button::selectable(on, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
    let r = ui.add(button.min_size(vec2(ui.available_width(), ROW_H)));
    seen.push((format!("language.item.{}", entry.tag), r.rect, true));
    *ok |= r.double_clicked() || r.triple_clicked();
    r.clicked()
}

/// Do not check spelling, half ticked while the shapes selected differ.
fn skip_box(ui: &mut Ui, d: &mut LanguageDialog, seen: &mut Seen) {
    let mut on = d.skip == Some(true);
    let words = RichText::new("Do not check spelling").font(theme::font(size::LABEL));
    let response = ui.add(egui::Checkbox::new(&mut on, words).indeterminate(d.skip.is_none()));
    seen.push(("language.noProofing".to_owned(), response.rect, true));
    if response.changed() {
        d.skip = Some(on);
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/language_dialog/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/language_dialog/seams.rs"]
mod seams;
