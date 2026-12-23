//! The sections, notes and finish of the Find and Replace window.

use egui::{Id, RichText, Ui, vec2};

use super::text_row::{TextRow, text_row};
use super::{Action, FindDialog, Mode, SPECIALS, Scope, group};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// What a frame of the Find window asked: an action or Close.
#[derive(Default)]
pub(super) struct Asked {
    pub(super) action: Option<Action>,
    pub(super) close: bool,
}

impl DiacraftApp {
    /// Notes the rects the window drew, for the control channel.
    pub(super) fn note_find_seen(&mut self, seen: Vec<(String, egui::Rect, bool)>) {
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
    }

    /// Restores the dialog unless it was closed; → whether its action runs.
    pub(super) fn restore_find_window(&mut self, d: FindDialog, open: bool, close: bool) -> bool {
        if !open || close {
            self.ui.find.dialog = None;
            return false;
        }
        self.ui.find.dialog = Some(d);
        true
    }
}

/// The window's rect once it is drawn.
pub(super) fn note_find_window<R>(shown: Option<egui::InnerResponse<R>>, seen: &mut Vec<(String, egui::Rect, bool)>) {
    if let Some(window) = shown {
        seen.push(("find.window".to_owned(), window.response.rect, true));
    }
}

/// Find what with its history and the Special list, and Replace with when it shows.
pub(super) fn find_what_and_replace(
    ui: &mut Ui,
    t: &Tokens,
    d: &mut FindDialog,
    history: &[String],
    with_history: &[String],
    asked: &mut Asked,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) {
    let focus = std::mem::take(&mut d.focus);
    // Find what, with the searches earlier and the Special list.
    let words = d.what.clone();
    let row =
        TextRow { caption: "Find what:", name: "find.what", text: &mut d.what, history, focus, action: &mut asked.action, close: &mut asked.close };
    text_row(ui, t, row, seen);
    // The match the dialog is at is one of the words it was found by: with other words there is none.
    if d.what != words {
        d.current = None;
    }
    ui.horizontal(|ui| {
        ui.add_space(86.0);
        let special = ui.menu_button(RichText::new("Special").font(theme::font(size::LABEL)).color(t.text), |ui| {
            for (words, code) in SPECIALS {
                let item = ui.button(RichText::new(format!("{words}  ({code})")).font(theme::font(size::LABEL)));
                seen.push((format!("find.special.{code}"), item.rect, true));
                if item.clicked() {
                    d.what.push_str(code);
                    d.focus = true;
                    d.current = None;
                    ui.close();
                }
            }
        });
        seen.push(("find.special".to_owned(), special.response.rect, true));
    });
    if d.mode == Mode::Replace {
        let row = TextRow {
            caption: "Replace with:",
            name: "find.with",
            text: &mut d.with,
            history: with_history,
            focus: false,
            action: &mut asked.action,
            close: &mut asked.close,
        };
        text_row(ui, t, row, seen);
    }
}

/// The scope and what to search in.
pub(super) fn find_search(ui: &mut Ui, t: &Tokens, d: &mut FindDialog, has_selection: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.add_space(2.0);
    group(ui, t, if d.mode == Mode::Find { "Search in" } else { "Search" }, |ui| {
        ui.horizontal(|ui| {
            for scope in Scope::ALL {
                let enabled = scope != Scope::Selection || has_selection || d.scope == Scope::Selection;
                let r = ui.add_enabled(
                    enabled,
                    egui::RadioButton::new(d.scope == scope, RichText::new(scope.caption()).font(theme::font(size::LABEL)).color(t.text)),
                );
                seen.push((format!("find.scope.{}", scope.name()), r.rect, enabled));
                if r.clicked() && d.scope != scope {
                    d.scope = scope;
                    d.current = None;
                }
            }
        });
        if d.mode == Mode::Find {
            ui.horizontal_wrapped(|ui| {
                for (on, caption, name) in [
                    (&mut d.in_text, "Shape text", "find.in.text"),
                    (&mut d.in_data, "Shape data", "find.in.data"),
                    (&mut d.in_name, "Shape name", "find.in.name"),
                    (&mut d.in_user, "User-defined cell", "find.in.user"),
                ] {
                    let r = ui.checkbox(on, RichText::new(caption).font(theme::font(size::LABEL)).color(t.text));
                    seen.push((name.to_owned(), r.rect, true));
                    if r.changed() {
                        d.current = None;
                    }
                }
            });
        }
    });
}

/// Match case and whole words.
pub(super) fn find_options(ui: &mut Ui, t: &Tokens, d: &mut FindDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    group(ui, t, "Options", |ui| {
        ui.horizontal(|ui| {
            let case = ui.checkbox(&mut d.match_case, RichText::new("Match case").font(theme::font(size::LABEL)).color(t.text));
            seen.push(("find.match_case".to_owned(), case.rect, true));
            let whole = ui.checkbox(&mut d.whole_words, RichText::new("Find whole words only").font(theme::font(size::LABEL)).color(t.text));
            seen.push(("find.whole_words".to_owned(), whole.rect, true));
            if case.changed() || whole.changed() {
                d.current = None;
            }
        });
    });
}

/// The Found in line, which also says what a button did or why it could not.
pub(super) fn find_found_in(ui: &mut Ui, t: &Tokens, d: &FindDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let colour = if d.line.problem { t.notice_text } else { t.text_dim };
    let words = if d.line.text.is_empty() { "Found in:".to_owned() } else { d.line.text.clone() };
    let said = ui.add(egui::Label::new(RichText::new(&words).font(theme::font(size::LABEL)).color(colour)).wrap());
    said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words));
    seen.push(("find.found_in".to_owned(), said.rect, true));
    ui.add_space(2.0);
}

/// Help, Replace, Replace All, Find Next and Close.
pub(super) fn find_buttons(ui: &mut Ui, d: &FindDialog, asked: &mut Asked, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        let window = ui.ctx().memory(|m| m.area_rect(Id::unique("find_dialog_window")));
        crate::window::widgets::dialog_help_in(ui, "find", None, window.or_else(|| Some(ui.clip_rect())));
        let mut buttons: Vec<(&str, &str, Option<Action>)> = Vec::new();
        if d.mode == Mode::Replace {
            buttons.push(("Replace", "find.replace", Some(Action::Replace)));
            buttons.push(("Replace All", "find.replace_all", Some(Action::ReplaceAll)));
        }
        buttons.push(("Find Next", "find.next", Some(Action::Next)));
        buttons.push(("Close", "find.close", None));
        for (label, name, what) in buttons {
            let ready = !d.what.is_empty() || what.is_none();
            let b = ui.add_enabled(ready, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(78.0, 24.0)));
            seen.push((name.to_owned(), b.rect, ready));
            if b.clicked() {
                match what {
                    Some(a) => asked.action = Some(a),
                    None => asked.close = true,
                }
            }
        }
    });
}
