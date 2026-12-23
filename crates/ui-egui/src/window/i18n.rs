//! The window's language: the person's choice, what `auto` makes of the system's preferred languages, the label of a ribbon control, and the format of dates.
//!
//! The catalogs and the lookups are `diacraft_i18n`'s. This module holds what the window keeps between frames (the system's languages, the language of a run that was
//! started in one, the choice of a window with no settings) and works out the language in effect. It says it to the crate before each frame is drawn, so that every lookup of
//! that frame is in it. The two window commands are `window.displayLanguage` and `window.regionalFormat`; the Options dialog's Language page sends them
//! (`options_dialog/language.rs`).

mod fetched;

use diacraft_i18n::limits::MAX_TAG_BYTES;
use diacraft_i18n::{AUTO, Catalogs, DEFAULT_SETTING, Lang, catalogs, context_text, current, set_language};

use crate::app::DiacraftApp;

/// The context of the ribbon's rows in a catalog.
pub(crate) const RIBBON: &str = "ribbon";

/// The context of a tab's name where a language says the tab another way than a control with the same English text.
pub(crate) const RIBBON_TAB: &str = "ribbon.tab";

/// The context of a group's name where a language says the group another way than a control with the same English text.
pub(crate) const RIBBON_GROUP: &str = "ribbon.group";

/// The longest language setting read as one, in bytes.
const MOST_TAG_BYTES: usize = MAX_TAG_BYTES;

/// How the dates of print headers and footers are written: by the system's regional settings, or by those of the language the window is shown in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum RegionalFormat {
    #[default]
    System,
    DisplayLanguage,
}

/// What the window keeps of the language between frames.
#[derive(Debug, Default)]
pub(crate) struct LanguageState {
    /// The system's preferred languages, most wanted first, which `auto` follows. The programs hand them in; a window with none is English under `auto`.
    system: Vec<String>,
    /// The language a flag, a variable or the page's address started this run in. It is not saved, and a choice made in the window replaces it.
    started_in: Option<String>,
    /// The choice and the format of dates of a window with no settings.
    choice: Option<String>,
    regional: RegionalFormat,
    /// The choice `now` was worked out from (`None`: it was not yet).
    seen: Option<String>,
    /// The language in effect (`None`: English).
    now: Option<Lang>,
    /// The languages whose fetched catalog could not be had.
    unfetched: Vec<&'static str>,
}

impl RegionalFormat {
    /// The word a settings file and the command use.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            RegionalFormat::System => "system",
            RegionalFormat::DisplayLanguage => "language",
        }
    }

    pub(crate) fn from_word(word: &str) -> Option<RegionalFormat> {
        [RegionalFormat::System, RegionalFormat::DisplayLanguage].into_iter().find(|f| f.word() == word)
    }
}

impl DiacraftApp {
    /// Tells the window the system's preferred languages, most wanted first ([`diacraft_i18n::system_languages`]), which the choice `auto` follows. The programs call it;
    /// a window that is not told shows English under `auto`.
    #[must_use]
    pub fn with_system_languages(mut self, languages: Vec<String>) -> DiacraftApp {
        self.ui.language.system = languages;
        self.ui.language.seen = None;
        self.resolve_language();
        self
    }

    /// Starts the window in the language `code` (`auto` or an offered code): a flag, a variable or the page's address. It is not saved, and a choice made in the window
    /// replaces it.
    #[must_use]
    pub fn with_language_override(mut self, code: impl Into<String>) -> DiacraftApp {
        self.ui.language.started_in = Some(code.into());
        self.resolve_language();
        self
    }

    /// The choice in effect: the one this run was started in, else the person's setting.
    pub(crate) fn language_choice(&self) -> &str {
        if let Some(code) = &self.ui.language.started_in {
            return code;
        }
        match self.prefs() {
            Some(profile) => &profile.get().interface.language,
            None => self.ui.language.choice.as_deref().unwrap_or(DEFAULT_SETTING),
        }
    }

    /// The language the window is shown in.
    pub(crate) fn display_language(&self) -> Lang {
        self.ui.language.now.unwrap_or(Lang::EN)
    }

    /// The code of the language the window is shown in (`en`, `de`).
    pub fn display_language_code(&self) -> &'static str {
        catalogs().info(self.display_language()).code
    }

    /// The language a choice names on this machine, as the window would show it.
    pub(crate) fn language_of_choice(&self, choice: &str) -> Lang {
        language_for(catalogs(), choice, &self.ui.language.system)
    }

    /// Works the language out again when the choice has changed.
    pub(crate) fn resolve_language(&mut self) {
        if self.ui.language.seen.as_deref() != Some(self.language_choice()) {
            let choice = self.language_choice().to_owned();
            self.ui.language.now = Some(language_for(catalogs(), &choice, &self.ui.language.system));
            self.ui.language.seen = Some(choice);
        }
    }

    /// Before a frame: the lookups of the frame are in the window's language.
    pub(crate) fn follow_display_language(&mut self) {
        self.resolve_language();
        set_language(self.display_language());
    }

    /// `window.displayLanguage`: takes `auto` or the code of an offered language (any case), keeps it and shows it from the next frame. `Err` says what it takes.
    pub(crate) fn set_display_language(&mut self, code: &str) -> Result<(), String> {
        let code = code.trim().to_ascii_lowercase();
        let offered = catalogs().offered();
        if code != AUTO && catalogs().lang(&code).is_none() {
            let codes: Vec<&str> = offered.iter().map(|info| info.code).collect();
            return Err(format!("`code` must be {AUTO} or one of {}, not `{}`", codes.join(", "), diacraft_engine::shown(&code, MAX_TAG_BYTES)));
        }
        self.ui.language.started_in = None;
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.language = code);
            }
            None => self.ui.language.choice = Some(code),
        }
        self.resolve_language();
        Ok(())
    }

    /// How dates are written in print headers and footers: the person's setting.
    pub(crate) fn regional_format(&self) -> RegionalFormat {
        match self.prefs() {
            Some(profile) => RegionalFormat::from_word(&profile.get().interface.region).unwrap_or_default(),
            None => self.ui.language.regional,
        }
    }

    /// `window.regionalFormat`: keeps how dates are written.
    pub(crate) fn set_regional_format(&mut self, format: RegionalFormat) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.region = format.word().to_owned());
            }
            None => self.ui.language.regional = format,
        }
    }

    /// The region a print writes its dates in: the language of the window when the person chose it, else the system's (`None`).
    pub(crate) fn print_region(&self) -> Option<String> {
        match self.regional_format() {
            RegionalFormat::System => None,
            RegionalFormat::DisplayLanguage => Some(self.display_language_code().to_owned()),
        }
    }
}

/// The label of a ribbon control, group or tab in the current language: the catalog's row for the English text in the context `ribbon`, else the plain row, else the English
/// text itself. Every label of the ribbon is drawn through this, so that a row in a catalog is all a translation takes.
pub(crate) fn ribbon_label(english: &str) -> &str {
    context_text(RIBBON, english)
}

/// The label of a place of the ribbon that may have a row of its own: the catalog's row for the English text in `context`, else what [`ribbon_label`] gives. One English
/// word can mean two things (Solid is a fill and a line), and a language with two words for them has a row in each context.
pub(crate) fn ribbon_label_in<'a>(context: &str, english: &'a str) -> &'a str {
    if context == RIBBON {
        return ribbon_label(english);
    }
    catalogs().get(current(), context, english).unwrap_or_else(|| ribbon_label(english))
}

/// Whether a language setting names a language: `auto`, or a tag of ASCII letters and digits joined by `-`, `_`, `.` or `@` (`de`, `pt-BR`, `fr_CA.UTF-8`,
/// `sr_RS@latin`), of at most [`MOST_TAG_BYTES`] bytes. Blanks around it count as nothing. A tag with no catalog names a language too: the window shows English.
pub(crate) fn names_a_language(setting: &str) -> bool {
    is_tag(setting.trim().as_bytes())
}

/// Whether `bytes` are one to [`MOST_TAG_BYTES`] ASCII letters, digits, `-`, `_`, `.` and `@`.
fn is_tag(bytes: &[u8]) -> bool {
    !bytes.is_empty() && bytes.len() <= MOST_TAG_BYTES && bytes.iter().all(|&b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'@'))
}

/// The language `choice` names: the system's preferred ones for `auto`, else the offered language with that code or the one a tag fits (`de-DE` is German); English when none.
fn language_for(catalogs: &Catalogs, choice: &str, system: &[String]) -> Lang {
    let choice = choice.trim();
    if choice.eq_ignore_ascii_case(AUTO) {
        let preferred: Vec<&str> = system.iter().map(String::as_str).collect();
        return catalogs.negotiate(&preferred);
    }
    catalogs.lang(choice).unwrap_or_else(|| catalogs.negotiate(&[choice]))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/i18n/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/ui-egui/src/window/i18n/kani_proofs.rs"]
mod kani_proofs;
