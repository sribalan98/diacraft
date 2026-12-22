//! Options, Language, Editing languages: the person's languages with Add, Remove and Set as Preferred, the first of them the preferred one.
//!
//! Each row says its proofing state when the engine says one, and a language without a dictionary offers Add a dictionary from a file once the engine has the
//! command. OK sends one `language.editing` when the list changed.

use egui::{Rect, RichText, Ui, vec2};
use serde_json::{Value, json};

use diacraft_engine::doc::lang;
use diacraft_engine::prefs::MAX_EDITING_LANGUAGES;
use diacraft_i18n::{nc_, tc};

use super::states::{is_missing, state_words};
use crate::app::DiacraftApp;
use crate::window::i18n::ribbon_label;
use crate::window::language_list::{LanguageBox, language_box, languages};
use crate::window::theme::{self, Tokens, size};

/// What the engine says of one language's proofing.
struct State {
    tag: String,
    words: &'static str,
    missing: bool,
}

/// What the group shows and will send.
pub(crate) struct EditingDraft {
    /// The languages when the dialog opened, and now: the first is the preferred one.
    start: Vec<String>,
    now: Vec<String>,
    /// The row marked.
    marked: usize,
    filter: String,
    /// Every language a person may add: the tag and its English name.
    known: Vec<(String, String)>,
    states: Vec<State>,
    /// Whether the engine can add a dictionary.
    can_add_dictionary: bool,
    /// Add a dictionary from a file was pressed in this frame.
    pick: bool,
}

/// The names the page's parts are noted under, with their rectangles and whether they can be pressed.
type Seen = Vec<(String, Rect, bool)>;

impl EditingDraft {
    /// The group as the window has the person's languages: the preferred one first, and `en-US` when the person has none, the language new drawings are then made
    /// in.
    pub(crate) fn of(app: &mut DiacraftApp) -> EditingDraft {
        let mut now: Vec<String> = app.session().editing_languages().iter().map(|tag| tag.as_str().to_owned()).collect();
        if now.is_empty() {
            now.push(lang::fallback_language().as_str().to_owned());
        }
        let listed = app.session.execute("language.list", &json!({})).unwrap_or_default();
        EditingDraft {
            start: now.clone(),
            now,
            marked: 0,
            filter: String::new(),
            known: languages(),
            states: states_of(&listed),
            can_add_dictionary: super::engine_has("language.add_dictionary"),
            pick: false,
        }
    }

    /// Reads the states of the languages again, after a dictionary was added.
    pub(crate) fn read_states(&mut self, app: &mut DiacraftApp) {
        let listed = app.session.execute("language.list", &json!({})).unwrap_or_default();
        self.states = states_of(&listed);
    }

    /// The command OK sends, when the list changed.
    pub(crate) fn change(&self) -> Option<(&'static str, Value)> {
        (self.now != self.start).then(|| ("language.editing", json!({"languages": self.now})))
    }

    /// Whether Add a dictionary from a file was pressed, once.
    pub(crate) fn take_dictionary_pick(&mut self) -> bool {
        std::mem::take(&mut self.pick)
    }

    fn state_of(&self, tag: &str) -> Option<&State> {
        self.states.iter().find(|s| s.tag == tag)
    }

    fn add(&mut self, tag: String) {
        if self.now.len() < MAX_EDITING_LANGUAGES && !self.now.contains(&tag) {
            self.now.push(tag);
            self.marked = self.now.len().saturating_sub(1);
        }
    }

    fn remove(&mut self) {
        if self.now.len() > 1 && self.marked < self.now.len() {
            self.now.remove(self.marked);
            self.marked = self.marked.min(self.now.len().saturating_sub(1));
        }
    }

    fn prefer(&mut self) {
        if self.marked > 0 && self.marked < self.now.len() {
            let tag = self.now.remove(self.marked);
            self.now.insert(0, tag);
            self.marked = 0;
        }
    }
}

/// The states of a `language.list` answer.
fn states_of(answer: &Value) -> Vec<State> {
    let listed = answer.get("languages").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    listed.iter().filter_map(|v| Some(State { tag: v.get("tag")?.as_str()?.to_owned(), words: state_words(v)?, missing: is_missing(v) })).collect()
}

/// The name of a language by its tag, the tag itself for one that is no tag.
fn name_of(tag: &str) -> String {
    lang::parse(tag).map_or_else(|_| tag.to_owned(), |t| lang::english_name(&t))
}

/// The group: its name, a row for each language and the buttons.
pub(crate) fn editing_languages_group(ui: &mut Ui, t: &Tokens, draft: &mut EditingDraft, seen: &mut Seen) {
    ui.label(RichText::new(tc!("ribbon", "Editing languages")).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.spacing_mut().item_spacing.y = 2.0;
    ui.add_space(4.0);
    rows(ui, t, draft, seen);
    ui.add_space(4.0);
    buttons(ui, draft, seen);
    let missing = draft.now.get(draft.marked).and_then(|tag| draft.state_of(tag)).is_some_and(|s| s.missing);
    if draft.can_add_dictionary && missing {
        let b = ui.add(egui::Button::new(RichText::new(tc!("ribbon", "Add a dictionary from a file...")).font(theme::font(size::LABEL))));
        seen.push(("options.editing.dictionary".to_owned(), b.rect, true));
        draft.pick |= b.clicked();
    }
    ui.add_space(4.0);
    let note = tc!("ribbon", "The preferred language is the language of new drawings. A drawing keeps its own languages.");
    let said = ui.add(egui::Label::new(RichText::new(note).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    seen.push(("options.editing.note".to_owned(), said.rect, true));
}

fn rows(ui: &mut Ui, t: &Tokens, draft: &mut EditingDraft, seen: &mut Seen) {
    let mut marked = None;
    for (at, tag) in draft.now.iter().enumerate() {
        let name = name_of(tag);
        let mut words = if at == 0 { tc!("ribbon", "{name} (preferred)").replace("{name}", &name) } else { name };
        if let Some(state) = draft.state_of(tag) {
            words = format!("{words} \u{b7} {}", ribbon_label(state.words));
        }
        let button = egui::Button::selectable(draft.marked == at, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
        let r = ui.add(button.min_size(vec2(ui.available_width().max(60.0), 22.0)).truncate());
        seen.push((format!("options.editing.row.{tag}"), r.rect, true));
        if r.clicked() {
            marked = Some(at);
        }
    }
    if let Some(at) = marked {
        draft.marked = at;
    }
}

/// Add, Remove and Set as Preferred, in a row that wraps in a narrow dialog.
fn buttons(ui: &mut Ui, draft: &mut EditingDraft, seen: &mut Seen) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let offered: Vec<(String, String)> = draft.known.iter().filter(|(tag, _)| !draft.now.contains(tag)).cloned().collect();
        let this = LanguageBox {
            name: "options.editing.add",
            languages: &offered,
            kept: [None, None],
            chosen: None,
            enabled: draft.now.len() < MAX_EDITING_LANGUAGES,
            width: 130.0,
            caption: Some(nc_!("ribbon", "Add a language")),
        };
        if let Some(tag) = language_box(ui, &this, &mut draft.filter, seen) {
            draft.add(tag);
        }
        let can_remove = draft.now.len() > 1;
        if plain_button(ui, tc!("ribbon", "Remove"), can_remove, "options.editing.remove", seen) {
            draft.remove();
        }
        if plain_button(ui, tc!("ribbon", "Set as Preferred"), draft.marked > 0, "options.editing.prefer", seen) {
            draft.prefer();
        }
    });
}

fn plain_button(ui: &mut Ui, label: &str, enabled: bool, key: &str, seen: &mut Seen) -> bool {
    let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(72.0, 22.0)));
    seen.push((key.to_owned(), b.rect, enabled));
    b.clicked()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/editing_languages/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/editing_languages/seams.rs"]
mod seams;
