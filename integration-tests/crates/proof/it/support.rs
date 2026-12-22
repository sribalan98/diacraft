//! Synthetic dictionaries and the lock that keeps one test at a time.

use std::sync::{Mutex, MutexGuard, PoisonError};

use diacraft_doc::lang::{Effective, Tag, parse};
use diacraft_proof::dicts::{CustomDictionaries, IgnoreList};
use diacraft_proof::{Checked, Load, Options, Sources, Span, Words, Work, check_paragraph};

static HELD: Mutex<()> = Mutex::new(());

pub const AFF: &str = "SET UTF-8\nTRY abcdefghijklmnopqrstuvwxyzé\n";

pub const ENGLISH: &[&str] = &["the", "cat", "sat", "dog", "bird", "a", "apple", "NASA", "colour", "and", "of", "one", "two"];
pub const GERMAN: &[&str] = &["die", "Katze", "Hund", "und"];

/// Holds the lock for the life of a test: craft-proof's dictionaries are shared by the process.
pub fn held() -> MutexGuard<'static, ()> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A `.dic` of `words`.
pub fn dic(words: &[&str]) -> String {
    format!("{}\n{}\n", words.len(), words.join("\n"))
}

pub fn tag(text: &str) -> Tag {
    parse(text).expect("a tag")
}

pub fn language(text: &str) -> Effective {
    Effective::Language(tag(text))
}

/// The sources with the synthetic English and German registered, loading on the caller's thread.
pub fn sources() -> Sources {
    let sources = Sources::new(Load::Now);
    sources.register(&tag("en-US"), AFF.as_bytes(), dic(ENGLISH).as_bytes()).expect("English registers");
    sources.register(&tag("de-DE"), AFF.as_bytes(), dic(GERMAN).as_bytes()).expect("German registers");
    sources
}

/// The spans of one language over the whole of `text`.
pub fn all(text: &str, language_tag: &str) -> Vec<Span> {
    vec![Span { range: 0..text.chars().count(), language: language(language_tag) }]
}

/// What one paragraph has, with no custom words.
pub fn check(sources: &Sources, text: &str, spans: &[Span], options: &Options) -> Checked {
    let (custom, ignored) = (CustomDictionaries::default(), IgnoreList::default());
    check_paragraph(text, spans, options, &Words { custom: &custom, ignored: &ignored }, sources, &mut Work::default())
}

/// The words found, in order.
pub fn found(checked: &Checked) -> Vec<&str> {
    checked.findings.iter().map(|f| f.word.as_str()).collect()
}

/// The words found in an English paragraph with the default options.
pub fn english(sources: &Sources, text: &str) -> Vec<String> {
    check(sources, text, &all(text, "en-US"), &Options::default()).findings.into_iter().map(|f| f.word).collect()
}
