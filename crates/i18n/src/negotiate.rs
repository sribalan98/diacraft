//! Choosing one of the offered languages from the system's preferred languages.
//!
//! The preferred languages are taken in order, and the first that an offered language fits wins: exactly, then by language and script, then by language and region, then by
//! language alone (`de-AT` is `de`). Chinese is told by script (`zh-CN` and `zh-SG` are `zh-hans`; `zh-TW`, `zh-HK` and `zh-MO` are `zh-hant` and never `zh-hans`), and
//! Portuguese by region (`pt-BR` is `pt-br`; bare `pt` and every other region try `pt-pt` first, then `pt-br`). The C and POSIX locales mean English.

use crate::lang::ENGLISH_CODE;
use crate::limits::{MAX_PREFERRED, MAX_TAG_BYTES};

/// The most subtags of a tag that are read; the rest are left out.
const MAX_SUBTAGS: usize = 8;

/// A tag, read: the C locale, or a language with the script and the region it names, in lower case.
#[derive(Debug, PartialEq, Eq)]
enum Tag {
    C,
    Language { language: String, script: Option<String>, region: Option<String> },
}

impl Tag {
    /// The tag `text` names: a system's locale (`de_DE.UTF-8@euro`, `LANGUAGE`'s `fr`) or a BCP 47 tag (`zh-Hant-TW`); `None` for text that is neither.
    fn read(text: &str) -> Option<Tag> {
        let text = text.trim();
        if text.is_empty() || text.len() > MAX_TAG_BYTES {
            return None;
        }
        // The encoding and the modifier of a system's locale say nothing of the language.
        let base = text.split(['.', '@']).next().unwrap_or_default();
        if base.eq_ignore_ascii_case("c") || base.eq_ignore_ascii_case("posix") {
            return Some(Tag::C);
        }
        let mut parts = base.split(['-', '_']);
        let language = parts.next().filter(|l| (2..=3).contains(&l.len()) && l.bytes().all(|b| b.is_ascii_alphabetic()))?.to_ascii_lowercase();
        let (mut script, mut region) = (None, None);
        for (n, part) in parts.enumerate() {
            if n >= MAX_SUBTAGS || part.is_empty() || part.len() > 8 || !part.bytes().all(|b| b.is_ascii_alphanumeric()) {
                return None;
            }
            let part = part.to_ascii_lowercase();
            // A single letter starts an extension (`u`, `x`): nothing after it names the language.
            if part.len() == 1 {
                break;
            }
            let letters = part.bytes().all(|b| b.is_ascii_alphabetic());
            if part.len() == 4 && letters && script.is_none() && region.is_none() {
                script = Some(part);
            } else if ((part.len() == 2 && letters) || (part.len() == 3 && part.bytes().all(|b| b.is_ascii_digit()))) && region.is_none() {
                region = Some(part);
            }
        }
        Some(Tag::Language { language, script, region })
    }
}

/// The index in `offered` (codes in lower case) of the language that fits the first of the `preferred` tags that any offered language fits, or `None` when none does. At
/// most [`MAX_PREFERRED`] tags are looked at, and a tag past [`MAX_TAG_BYTES`] or with a character no tag has names no language.
pub fn best_match(preferred: &[&str], offered: &[&str]) -> Option<usize> {
    for text in preferred.iter().take(MAX_PREFERRED) {
        let found = match Tag::read(text) {
            Some(Tag::C) => position(offered, ENGLISH_CODE),
            Some(Tag::Language { language, script, region }) => {
                candidates(&language, script.as_deref(), region.as_deref()).iter().find_map(|code| position(offered, code))
            }
            None => None,
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

fn position(offered: &[&str], code: &str) -> Option<usize> {
    offered.iter().position(|o| o.eq_ignore_ascii_case(code))
}

/// The codes to look for, most wanted first.
fn candidates(language: &str, script: Option<&str>, region: Option<&str>) -> Vec<String> {
    match language {
        "zh" => chinese(script, region),
        "pt" => portuguese(region),
        _ => general(language, script, region),
    }
}

/// The language with the script and the region it came with, then with fewer parts: `de-latn-at`, `de-latn`, `de-at`, `de`.
fn general(language: &str, script: Option<&str>, region: Option<&str>) -> Vec<String> {
    let mut out = Vec::new();
    if let (Some(script), Some(region)) = (script, region) {
        out.push(format!("{language}-{script}-{region}"));
    }
    if let Some(script) = script {
        out.push(format!("{language}-{script}"));
    }
    if let Some(region) = region {
        out.push(format!("{language}-{region}"));
    }
    out.push(language.to_owned());
    out
}

/// Chinese is simplified or traditional, never the bare language: the script says which, and with none the region does (`TW`, `HK` and `MO` are traditional; every other
/// region and none is simplified).
fn chinese(script: Option<&str>, region: Option<&str>) -> Vec<String> {
    let script = match (script, region) {
        (Some(script @ ("hans" | "hant")), _) => script,
        (Some(_), _) => return Vec::new(),
        (None, Some("tw" | "hk" | "mo")) => "hant",
        (None, _) => "hans",
    };
    let mut out = Vec::new();
    if let Some(region) = region {
        out.push(format!("zh-{script}-{region}"));
    }
    out.push(format!("zh-{script}"));
    out
}

/// Brazilian Portuguese for `pt-BR`; European Portuguese first for bare `pt` and every other region, and Brazilian when that is not offered.
fn portuguese(region: Option<&str>) -> Vec<String> {
    if region == Some("br") { vec!["pt-br".to_owned()] } else { vec!["pt-pt".to_owned(), "pt-br".to_owned()] }
}
