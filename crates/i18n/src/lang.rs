//! A language the window can be shown in: its code, its name in itself and what the Options page says of its translation.

use crate::limits::OFFERED_BELOW_THE_SHARE;

/// The setting that follows the system's preferred languages.
pub const AUTO: &str = "auto";

/// What the setting holds before a person chooses a language: the system's preferred languages, so that DiaCraft starts in the system's language and in English when no
/// offered language matches. This is the one place the start language is chosen.
pub const DEFAULT_SETTING: &str = AUTO;

/// The code of English, the language of the source text.
pub const ENGLISH_CODE: &str = "en";

/// English, which every list starts with.
pub const ENGLISH: LangInfo = LangInfo { code: ENGLISH_CODE, name: "English", rtl: false, scripts: &["Latn"], ai: false };

/// A language the window is offered in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LangInfo {
    /// The code, in lower case (`de`, `pt-br`): the folder of its catalog and the value of the setting.
    pub code: &'static str,
    /// The language's name in itself, as the list in Options shows it (`Deutsch`).
    pub name: &'static str,
    /// Whether the language is written from right to left.
    pub rtl: bool,
    /// The scripts the language is written in (`Latn`).
    pub scripts: &'static [&'static str],
    /// Whether an AI model wrote the translation, which the page says in a line of its own.
    pub ai: bool,
}

impl LangInfo {
    /// Whether the language is offered below the share the design asks for ([`OFFERED_BELOW_THE_SHARE`]): most of the window is still English in it.
    pub fn translated_in_part(&self) -> bool {
        OFFERED_BELOW_THE_SHARE.contains(&self.code)
    }
}
