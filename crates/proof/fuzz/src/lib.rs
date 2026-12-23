//! The inputs and the properties of the proofing fuzz targets. It is a library so that the crate's own tests include this file
//! (`integration-tests/crates/proof/it/fuzz.rs`) and hold crafted inputs to the same law the fuzzer holds the bytes to.
//!
//! **The properties.** Nothing panics or hangs. A word list that reads and writes within the cap reads back to the same words, and a dictionary of it takes each of its
//! words. Whatever bytes are a dictionary pair, registering it and checking with it does not fail. The findings of any text and spans are inside the text, in order, on
//! character boundaries, never overlapping, and name the text they cover. An archive that is added gives pairs with plain names and files within their caps.

use std::sync::Once;

use diacraft_doc::lang::{Effective, Tag, parse};
use diacraft_proof::dicts::{CustomDictionaries, Dictionary, IgnoreList, MAX_DICT_FILE, read, write};
use diacraft_proof::sources::{MAX_DICTIONARY_FILE, import_archive};
use diacraft_proof::{Load, Options, Sources, Span, Words, Work, check_paragraph, suggest};

const AFF: &[u8] = b"SET UTF-8\nTRY abcdefghijklmnopqrstuvwxyz\n";

fn tag(text: &str) -> Option<Tag> {
    parse(text).ok()
}

/// The sources with a synthetic English and German.
fn sources() -> Sources {
    static REGISTERED: Once = Once::new();
    let sources = Sources::new(Load::Now);
    REGISTERED.call_once(|| {
        for language in ["en-US", "de-DE"] {
            if let Some(tag) = tag(language) {
                let _ = sources.register(&tag, AFF, b"3\ncat\ndog\nbird\n");
            }
        }
    });
    sources
}

/// The bytes of a word list.
pub fn custom_dictionary(data: &[u8]) {
    let Ok(list) = read(data) else { return };
    let words: Vec<String> = list.words().map(str::to_owned).collect();
    // A list at the cap with no final line end, or one of UTF-16 that grows as UTF-8, is written past the cap and is then not read.
    let written = write(&list);
    if written.len() <= MAX_DICT_FILE {
        let again = read(&written).map(|l| l.words().map(str::to_owned).collect::<Vec<_>>());
        assert_eq!(again.as_deref(), Ok(words.as_slice()), "what is written reads back");
    }
    let mut dictionaries = CustomDictionaries::default();
    dictionaries.add(Dictionary { language: "all".to_owned(), ..Dictionary::default() }, &list);
    let mut ignored = IgnoreList::default();
    let Some(language) = tag("en-US") else { return };
    for word in words.iter().take(64) {
        assert!(dictionaries.contains(word, &language), "{word:?}");
        if ignored.add(word).is_ok() {
            assert!(ignored.contains(word), "{word:?}");
        }
    }
}

/// An `.aff` and a `.dic`: the first two bytes say how long the `.aff` is.
pub fn dictionary_pair(data: &[u8]) {
    let Some((head, rest)) = data.split_at_checked(2) else { return };
    let cut = usize::from(u16::from_le_bytes([head.first().copied().unwrap_or(0), head.get(1).copied().unwrap_or(0)])).min(rest.len());
    let (aff, dic) = rest.split_at(cut);
    let Some(language) = tag("qaa") else { return };
    let sources = Sources::new(Load::Now);
    if sources.register(&language, aff, dic).is_ok() {
        let text = String::from_utf8_lossy(dic.get(..dic.len().min(256)).unwrap_or_default()).into_owned();
        check(&sources, &text, &[Span { range: 0..text.chars().count(), language: Effective::Language(language.clone()) }]);
        let _ = suggest(text.split_whitespace().next().unwrap_or("cat"), &language, 5, &sources);
        // Forget the pair, so that a run does not meet the cap of registered languages.
        sources.unregister(&language);
    }
}

/// A text and spans: the first byte counts the spans, each of three bytes (start, length, language), and the rest is the text.
pub fn check_text(data: &[u8]) {
    let Some((&count, rest)) = data.split_first() else { return };
    let taken = usize::from(count % 16).saturating_mul(3).min(rest.len());
    let (head, body) = rest.split_at(taken);
    let text = String::from_utf8_lossy(body).into_owned();
    let spans: Vec<Span> = head
        .as_chunks::<3>()
        .0
        .iter()
        .map(|c| {
            let (from, len) = (usize::from(c[0]), usize::from(c[1]));
            let language = match c[2] % 4 {
                0 => tag("en-US").map(Effective::Language),
                1 => tag("de-DE").map(Effective::Language),
                2 => tag("qaa").map(Effective::Language),
                _ => Some(Effective::None),
            };
            Span { range: from..from.saturating_add(len), language: language.unwrap_or(Effective::None) }
        })
        .collect();
    check(&sources(), &text, &spans);
}

/// Checks `text` and holds the findings to the law.
fn check(sources: &Sources, text: &str, spans: &[Span]) {
    let (custom, ignored) = (CustomDictionaries::default(), IgnoreList::default());
    let words = Words { custom: &custom, ignored: &ignored };
    let mut work = Work::default();
    let checked = check_paragraph(text, spans, &Options::default(), &words, sources, &mut work);
    assert!(work.bytes <= text.len() as u64);
    let chars: Vec<char> = text.chars().collect();
    let mut end = 0;
    for f in &checked.findings {
        assert!(f.start >= end && f.start < f.end && f.end <= chars.len(), "{f:?} after {end}");
        assert_eq!(chars.get(f.start..f.end).map(|c| c.iter().collect::<String>()).as_deref(), Some(f.word.as_str()), "{f:?}");
        end = f.end;
    }
}

/// The bytes of an archive.
pub fn add_dictionary_archive(data: &[u8]) {
    let Ok(pairs) = import_archive(data) else { return };
    for pair in &pairs {
        assert!(!pair.name.starts_with('.') && pair.name.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-.@".contains(&b)), "{:?}", pair.name);
        assert!(pair.aff.len() <= MAX_DICTIONARY_FILE && pair.dic.len() <= MAX_DICTIONARY_FILE);
        for (name, _) in &pair.licences {
            assert!(!name.contains('/') && !name.contains('\\') && !name.starts_with('.'), "{name:?}");
        }
    }
}
