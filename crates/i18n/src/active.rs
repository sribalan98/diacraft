//! The catalogs the program looks texts up in, and the language it shows them in.
//!
//! Both are the program's: the window sets the language before it draws a frame (`set_language`), and the macros read it. A program that never says one shows English.

use std::sync::{PoisonError, RwLock};

use craft_i18n::Lang;

use crate::catalogs::Catalogs;
use crate::lang::LangInfo;

/// What the program has chosen; nothing before a choice (the built-in catalogs, English).
static ACTIVE: RwLock<Option<Active>> = RwLock::new(None);

#[derive(Clone, Copy)]
struct Active {
    catalogs: &'static Catalogs,
    language: Lang,
}

fn active() -> Active {
    let chosen = *ACTIVE.read().unwrap_or_else(PoisonError::into_inner);
    chosen.unwrap_or_else(|| Active { catalogs: Catalogs::embedded(), language: Lang::EN })
}

/// The catalogs lookups are made in: the built-in ones, unless [`install`] put others in their place.
pub fn catalogs() -> &'static Catalogs {
    active().catalogs
}

/// The language texts are looked up in now: English until [`set_language`] says another.
pub fn current() -> Lang {
    active().language
}

/// Shows texts in `language`, a language of [`catalogs`], from now on.
pub fn set_language(language: Lang) {
    let catalogs = active().catalogs;
    *ACTIVE.write().unwrap_or_else(PoisonError::into_inner) = Some(Active { catalogs, language });
}

/// Looks texts up in `catalogs` from now on, in English until [`set_language`] says another. The catalogs live to the end of the program.
pub fn install(catalogs: Catalogs) -> &'static Catalogs {
    let catalogs: &'static Catalogs = Box::leak(Box::new(catalogs));
    *ACTIVE.write().unwrap_or_else(PoisonError::into_inner) = Some(Active { catalogs, language: Lang::EN });
    catalogs
}

/// The languages offered: English first, then the others by code.
pub fn offered() -> &'static [LangInfo] {
    catalogs().offered()
}

/// `source` in the current language, or `source` itself (`tl!`).
pub fn text(source: &str) -> &str {
    let now = active();
    now.catalogs.t(now.language, source)
}

/// `source` in the current language for a `context` (`tc!`).
pub fn context_text<'a>(context: &str, source: &'a str) -> &'a str {
    let now = active();
    now.catalogs.tc(now.language, context, source)
}

/// A command's label by its `id` in the current language (`tid!`).
pub fn label<'a>(id: &str, label: &'a str) -> &'a str {
    let now = active();
    now.catalogs.tid(now.language, id, label)
}

/// The wording of a count in the current language (`tn!`).
pub fn count(n: u64, one: &str, other: &str) -> String {
    let now = active();
    now.catalogs.count(now.language, n, one, other)
}
