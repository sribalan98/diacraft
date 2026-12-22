//! The Language page of the Options dialog: the display language, the editing languages and how dates are written.
//!
//! The first group lists **Use the system's language** (with the name of the language it picks on this machine) and then every offered language by its own name; OK sends
//! `window.displayLanguage` when the choice changed, and the window shows it from the next frame. Under the list, for the language chosen in it and in that language, stand
//! the line that says an AI translated it (with the link to how a correction is sent) and, for a language that holds only the ribbon and this page, a line that says so.
//! The second group is **Editing languages** (`proof/editing_languages.rs`; `language.editing`). The third is **Regional format**, for the dates of print headers and footers
//! (`window.regionalFormat`).

use diacraft_i18n::{AUTO, Lang, catalogs, n_, tc};
use egui::{RichText, Ui};
use serde_json::{Value, json};

use super::OptionsDialog;
use crate::app::DiacraftApp;
use crate::window::i18n::RegionalFormat;
use crate::window::proof::{EditingDraft, editing_languages_group};
use crate::window::theme::{self, Tokens, size};

/// Where the line under the list leads: how a correction of a translation is sent.
pub(super) const GUIDE_URL: &str = "https://github.com/intergrado/diacraft/blob/main/docs/translating.md";

/// The line under a language an AI translated, in the language itself once it has a row.
const AI_LINE: &str = n_!("Translated with AI; corrections welcome");

/// The line under a language whose translation covers a part of the window: it names the parts that are translated.
const PART_LINE: &str =
    n_!("The ribbon, the mini toolbar, the drawing's right-click menu, this page and some dialogs are translated so far. The rest is in English.");

/// What the page shows and will send.
pub(super) struct LanguageDraft {
    /// The row that was marked when the dialog opened, and the one marked now: `auto` or a code.
    chosen_start: String,
    chosen: String,
    /// How dates are written when the dialog opened, and now.
    format_start: RegionalFormat,
    format: RegionalFormat,
    /// The language `auto` picks on this machine.
    system: Lang,
    /// The Editing languages group.
    pub(super) editing: EditingDraft,
    /// The link of the AI line was clicked: the dialog opens it after its frame.
    open_guide: bool,
}

impl LanguageDraft {
    /// The page as the window has it. A setting that is a tag rather than a code (`de-DE`) marks the row of the language it shows.
    pub(super) fn of(app: &mut DiacraftApp) -> LanguageDraft {
        let choice = app.language_choice().trim().to_ascii_lowercase();
        let chosen = if choice == AUTO || catalogs().lang(&choice).is_some() { choice } else { app.display_language_code().to_owned() };
        let format = app.regional_format();
        let system = app.language_of_choice(AUTO);
        let editing = EditingDraft::of(app);
        LanguageDraft { chosen_start: chosen.clone(), chosen, format_start: format, format, system, editing, open_guide: false }
    }

    /// The window commands OK sends: one for each group that was changed.
    pub(super) fn changes(&self) -> Vec<(&'static str, Value)> {
        let mut out = Vec::new();
        if self.chosen != self.chosen_start {
            out.push(("window.displayLanguage", json!({"code": self.chosen})));
        }
        out.extend(self.editing.change());
        if self.format != self.format_start {
            out.push(("window.regionalFormat", json!({"format": self.format.word()})));
        }
        out
    }

    /// Whether the link was clicked, once.
    pub(super) fn take_guide_click(&mut self) -> bool {
        std::mem::take(&mut self.open_guide)
    }

    /// The code of the language the marked row stands for.
    pub(super) fn previewed(&self) -> &'static str {
        catalogs().info(self.marked()).code
    }

    /// The language the marked row stands for.
    fn marked(&self) -> Lang {
        if self.chosen == AUTO { self.system } else { catalogs().lang(&self.chosen).unwrap_or(Lang::EN) }
    }
}

/// The page.
pub(super) fn language_page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.label(RichText::new(tc!("ribbon", "Language")).font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    display_language_group(ui, t, &mut dialog.language, seen);
    ui.add_space(12.0);
    editing_languages_group(ui, t, &mut dialog.language.editing, seen);
    ui.add_space(12.0);
    regional_format_group(ui, t, &mut dialog.language, seen);
}

/// The name of a group of the page.
fn group_name(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.spacing_mut().item_spacing.y = 2.0;
    ui.add_space(4.0);
}

/// One radio row of the page.
fn row<V: PartialEq>(ui: &mut Ui, t: &Tokens, current: &mut V, value: V, words: &str, name: String, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let radio = ui.radio_value(current, value, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
    seen.push((name, radio.rect, true));
}

/// Display language: follow the system, or one of the offered languages, then what the chosen language's translation is.
fn display_language_group(ui: &mut Ui, t: &Tokens, draft: &mut LanguageDraft, seen: &mut Vec<(String, egui::Rect, bool)>) {
    group_name(ui, t, tc!("ribbon", "Display language"));
    let system = tc!("ribbon", "Use the system's language (now: {name})").replace("{name}", catalogs().info(draft.system).name);
    row(ui, t, &mut draft.chosen, AUTO.to_owned(), &system, "options.language.auto".to_owned(), seen);
    for info in catalogs().offered() {
        row(ui, t, &mut draft.chosen, info.code.to_owned(), info.name, format!("options.language.{}", info.code), seen);
    }
    translation_lines(ui, t, draft, seen);
}

/// The lines under the list, in the language the marked row stands for.
fn translation_lines(ui: &mut Ui, t: &Tokens, draft: &mut LanguageDraft, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let language = draft.marked();
    let info = catalogs().info(language);
    ui.add_space(6.0);
    if info.ai {
        // Drawn as the help pane draws a link: the theme's text colour would hide that it is one.
        let link = ui.link(RichText::new(catalogs().tc(language, "ribbon", AI_LINE)).font(theme::font(size::LABEL)).color(t.accent).underline());
        seen.push(("options.language.ai".to_owned(), link.rect, true));
        draft.open_guide |= link.clicked();
    }
    if info.translated_in_part() {
        let words = catalogs().tc(language, "ribbon", PART_LINE);
        let said = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
        seen.push(("options.language.partial".to_owned(), said.rect, true));
    }
}

/// Regional format: by the system, or by the display language. It is used for the dates of print headers and footers.
fn regional_format_group(ui: &mut Ui, t: &Tokens, draft: &mut LanguageDraft, seen: &mut Vec<(String, egui::Rect, bool)>) {
    group_name(ui, t, tc!("ribbon", "Regional format"));
    let rows =
        [(RegionalFormat::System, tc!("ribbon", "As the system")), (RegionalFormat::DisplayLanguage, tc!("ribbon", "As the display language"))];
    for (format, words) in rows {
        row(ui, t, &mut draft.format, format, words, format!("options.regional.{}", format.word()), seen);
    }
    ui.add_space(4.0);
    let note = tc!("ribbon", "The dates of print headers and footers follow this choice.");
    let said = ui.add(egui::Label::new(RichText::new(note).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    seen.push(("options.regional.note".to_owned(), said.rect, true));
}
