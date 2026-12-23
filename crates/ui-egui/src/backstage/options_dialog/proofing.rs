//! The Proofing page of the Options dialog: what the spelling check skips and flags, the custom dictionaries and
//! checking as you type. OK sends one `proofing.options` with the settings that were changed.

use diacraft_i18n::tl;
use egui::{RichText, Ui};
use serde_json::{Map, Value, json};

use super::{OptionsDialog, check_row, row};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};

/// The settings in the order of the page: the first five are of correcting spelling, the last two of checking as you type.
const SETTINGS: [Setting; 7] = [
    Setting { key: "ignore_uppercase", label: || tl!("Ignore words in UPPERCASE") },
    Setting { key: "ignore_numbers", label: || tl!("Ignore words that contain numbers") },
    Setting { key: "ignore_internet", label: || tl!("Ignore Internet and file addresses") },
    Setting { key: "flag_repeated", label: || tl!("Flag repeated words") },
    Setting { key: "main_dictionary_only", label: || tl!("Suggest from main dictionary only") },
    Setting { key: "check_as_you_type", label: || tl!("Check spelling as you type") },
    Setting { key: "hide_errors", label: || tl!("Hide spelling errors") },
];

const MAIN_ONLY: usize = 4;
const AS_YOU_TYPE: usize = 5;

/// One setting of the page: its key of `proofing.options`, and its words.
struct Setting {
    key: &'static str,
    label: fn() -> &'static str,
}

/// What the page shows, and what it showed when the dialog opened.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct ProofingDraft {
    start: [bool; 7],
    now: [bool; 7],
}

impl ProofingDraft {
    /// The settings as `proofing.options` says them now.
    pub(super) fn of(app: &mut DiacraftApp) -> ProofingDraft {
        let answer = app.session.execute("proofing.options", &json!({})).unwrap_or_default();
        let mut start = [false; 7];
        for (slot, setting) in start.iter_mut().zip(&SETTINGS) {
            *slot = answer.get(setting.key).and_then(Value::as_bool) == Some(true);
        }
        ProofingDraft { start, now: start }
    }

    /// The command OK sends, if a box was changed.
    pub(super) fn change(&self) -> Option<(&'static str, Value)> {
        let changed: Map<String, Value> = SETTINGS
            .iter()
            .zip(self.start.iter().zip(self.now))
            .filter(|(_, (start, now))| **start != *now)
            .map(|(setting, (_, now))| (setting.key.to_owned(), Value::Bool(now)))
            .collect();
        (!changed.is_empty()).then_some(("proofing.options", Value::Object(changed)))
    }
}

/// The page.
pub(super) fn proofing_page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.label(RichText::new(tl!("Proofing")).font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    later_button(ui, t, tl!("AutoCorrect Options..."), "options.proofing.autocorrect", tl!("AutoCorrect comes in DiaCraft 0.3.1."), seen);
    ui.add_space(8.0);
    group(ui, t, tl!("When correcting spelling"));
    for n in 0..=MAIN_ONLY {
        box_row(ui, t, &mut dialog.proofing, n, true, seen);
    }
    ui.add_space(4.0);
    let works = !dialog.proofing.now.get(MAIN_ONLY).copied().unwrap_or(false);
    let custom = button(
        ui,
        t,
        tl!("Custom Dictionaries..."),
        works,
        "options.proofing.dictionaries",
        tl!("Custom dictionaries are not used while Suggest from main dictionary only is on."),
        seen,
    );
    dialog.proofing_dictionaries |= custom;
    ui.add_space(10.0);
    group(ui, t, tl!("When checking as you type"));
    for n in AS_YOU_TYPE..SETTINGS.len() {
        // Hide spelling errors is a part of checking as you type.
        let works = n == AS_YOU_TYPE || dialog.proofing.now.get(AS_YOU_TYPE).copied().unwrap_or(false);
        box_row(ui, t, &mut dialog.proofing, n, works, seen);
    }
    check_row(
        ui,
        t,
        row(
            tl!("Check grammar (DiaCraft)"),
            false,
            false,
            "options.proofing.grammar".to_owned(),
            tl!("Grammar checking is planned for a later release."),
        ),
        seen,
    );
}

fn group(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.spacing_mut().item_spacing.y = 2.0;
}

fn box_row(ui: &mut Ui, t: &Tokens, draft: &mut ProofingDraft, n: usize, works: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let Some((setting, on)) = SETTINGS.get(n).zip(draft.now.get_mut(n)) else { return };
    let quiet = if n == AS_YOU_TYPE + 1 { tl!("Turn on Check spelling as you type first.") } else { "" };
    if check_row(ui, t, row((setting.label)(), *on, works, format!("options.proofing.{}", setting.key), quiet), seen) {
        *on = !*on;
    }
}

/// A button of the page: whether it was pressed. One that does not work says why in its tip.
fn button(ui: &mut Ui, t: &Tokens, label: &str, works: bool, name: &str, why: &str, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    let words = RichText::new(label).font(theme::font(size::LABEL)).color(if works { t.text } else { t.text_disabled });
    let response = ui.add_enabled(works, egui::Button::new(words));
    seen.push((name.to_owned(), response.rect, works));
    if works { response.clicked() } else { response.disabled_screen_tip(why).clicked() }
}

/// A button whose dialog a later version brings.
fn later_button(ui: &mut Ui, t: &Tokens, label: &str, name: &str, why: &str, seen: &mut Vec<(String, egui::Rect, bool)>) {
    button(ui, t, label, false, name, why, seen);
}
